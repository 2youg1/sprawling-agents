// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

mod framing;

use std::sync::Arc;

use axum::extract::State;
use axum::extract::ws::{Message, Utf8Bytes, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use kernel::{AxCode, AxError, Seq};
use tokio::sync::broadcast;
use tokio::task::JoinHandle;

use crate::answer::Answer;
use crate::frames::{Answered, Ask, AskId, AskOutcome, ClientFrame, Query, Sample, ServerFrame};
use crate::reception::inbound::Inbound;
use crate::reception::{
    Keys, SessionState, SessionStep, Standing, Stream, WelcomeFacts, decide_frame, decide_standing,
};
use crate::reply::{Delivered, Outcome, Reply};

use super::config::{Answering, ShellState};
use super::seat::Seat;
use framing::{Arrival, Ending, drained, framed, write_frame};

pub(crate) async fn upgrade(
    State(state): State<Arc<ShellState>>,
    ws: WebSocketUpgrade,
) -> Response {
    ws.on_upgrade(move |socket| session(socket, state))
}

async fn session(mut socket: WebSocket, state: Arc<ShellState>) {
    let mut phase = SessionState::AwaitingHello;
    let mut inbound = Inbound::new();
    let mut events = state.events.subscribe();
    let mut deltas = state.deltas.subscribe();
    let mut logs = state.logs.subscribe();
    let mut outputs = state.outputs.subscribe();

    let (reported, mut reports) = tokio::sync::mpsc::unbounded_channel::<ServerFrame>();

    let mut stream = Stream::opening();
    let mut watching: Option<Watching> = None;
    let mut seat: Option<Seat> = None;
    let mut history = None;
    let mut buffered = None;
    loop {
        tokio::select! {
            incoming = receive_text(&mut socket, &mut buffered, history.is_none()) => {
                let Some(text) = incoming else { return };
                let (step, presented) = judged(&state, phase, &mut inbound, &text);
                match step {
                    SessionStep::Welcome(welcome) => {
                        match state.door.seat(presented) {
                            Ok(seated) => seat = Some(seated),
                            Err(error) => {

                                let _unsent: Result<(), ()> = send(&mut socket, &ServerFrame::Refusal(Box::new(error))).await;
                                return;
                            }
                        }
                        phase = SessionState::Live;
                        stream = Stream::Even(welcome.resume_from);
                        if send(&mut socket, &ServerFrame::Welcome(*welcome)).await.is_err() {
                            return;
                        }
                        for written in (state.outputs_so_far)() {
                            if send(&mut socket, &ServerFrame::Output(written)).await.is_err() {
                                return;
                            }
                        }
                    }
                    SessionStep::Deliver(command) => {
                        let back = reported.clone();
                        let key = command.idem().copied();
                        let reply = Reply::outcomes(move |outcome| {
                            let frame = match outcome {
                                Outcome::Accepted(key) => ServerFrame::Accepted(key),
                                Outcome::Refused(error) => ServerFrame::Refusal(Box::new(error.for_request(key))),
                            };
                            match back.send(frame) {
                                Ok(()) => Delivered::ToThePeer,
                                Err(_) => Delivered::PeerGone,
                            }
                        });
                        if let Err(error) = (state.commands)(*command, reply)
                            && send(&mut socket, &ServerFrame::Refusal(Box::new(error.for_request(key)))).await.is_err() {
                            return;
                        }
                    }
                    SessionStep::Answer(ask) => {
                        let recovering = matches!(ask.query, Query::HistoryRange { .. });
                        let mut answer = AnswerTask::start(Arc::clone(&state.queries), *ask);
                        if recovering {
                            history = Some(answer);
                        } else if send(&mut socket, &answer.finish().await).await.is_err() {
                            return;
                        }
                    }
                    SessionStep::Watch(watched) => {
                        let samples = watching
                            .take()
                            .map_or_else(|| state.monitor.samples.subscribe(), |(_, samples)| samples);
                        watching = Some(((state.monitor.watch)(watched), samples));
                    }
                    SessionStep::Release => watching = None,
                    SessionStep::Beat(beat) => (state.monitor.beat)(beat),
                    SessionStep::Refuse { error, close } => {
                        if send(&mut socket, &ServerFrame::Refusal(error)).await.is_err() {
                            return;
                        }
                        if close {
                            return;
                        }
                    }
                }
            }

            frame = settled(history.as_mut()), if history.is_some() => {
                history = None;
                if send(&mut socket, &frame).await.is_err() {
                    return;
                }
            }

            () = seated(&mut seat) => {
                let presented = seat.as_ref().and_then(Seat::presented);
                let standing = state.door.pairing(&state.face, presented).map(decide_standing);
                let error = match standing {
                    Ok(Standing::Stands) => continue,
                    Ok(Standing::Ends(error)) => error,
                    Err(error) => Box::new(error),
                };

                let _unsent: Result<(), ()> = send(&mut socket, &ServerFrame::Refusal(error)).await;
                return;
            }

            late = reports.recv() => {
                let Some(frame) = late else { return };
                if send(&mut socket, &frame).await.is_err() {
                    return;
                }
            }
            event = events.recv() => {

                let first = match event {
                    Ok(committed) => Arrival::Record(committed.record().seq(), committed),
                    Err(broadcast::error::RecvError::Lagged(_)) => Arrival::Skipped,
                    Err(broadcast::error::RecvError::Closed) => return,
                };
                let (arrivals, ending) = drained(first, &mut events);
                let (said, next) = framed(stream, phase, arrivals);
                stream = next;
                if write_frame(&mut socket, said).await.is_err() {
                    return;
                }
                match ending {
                    Ending::Open => {}
                    Ending::Closed => return,
                }
            }

            said = deltas.recv() => {
                match said {
                    Ok(delta) => {
                        if phase == SessionState::Live
                            && send(&mut socket, &ServerFrame::Delta(delta)).await.is_err() {
                            return;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => return,
                }
            }

            written = logs.recv() => {
                match written {
                    Ok(line) => {
                        if phase == SessionState::Live
                            && send(&mut socket, &ServerFrame::Log(line)).await.is_err() {
                            return;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => return,
                }
            }

            written = outputs.recv() => {
                match written {
                    Ok(piece) => {
                        if phase == SessionState::Live
                            && send(&mut socket, &ServerFrame::Output(piece)).await.is_err() {
                            return;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => return,
                }
            }
            read = next_sample(&mut watching) => {
                match read {
                    Ok(sample) => {
                        if send(&mut socket, &ServerFrame::Monitor(sample)).await.is_err() {
                            return;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => watching = None,
                }
            }
        }
    }
}

async fn receive_text(
    socket: &mut WebSocket,
    buffered: &mut Option<Utf8Bytes>,
    deliver: bool,
) -> Option<Utf8Bytes> {
    if deliver && let Some(text) = buffered.take() {
        return Some(text);
    }
    while buffered.is_none() {
        match socket.recv().await? {
            Ok(Message::Text(text)) if deliver => return Some(text),
            Ok(Message::Text(text)) => *buffered = Some(text),
            Ok(Message::Binary(_) | Message::Ping(_) | Message::Pong(_) | Message::Close(_)) => {}
            Err(_) => return None,
        }
    }
    std::future::pending().await
}

fn judged(
    state: &ShellState,
    phase: SessionState,
    inbound: &mut Inbound,
    text: &str,
) -> (SessionStep, Option<String>) {
    let frame = match inbound.read(text) {
        Ok(frame) => frame,
        Err(unreadable) => return (unreadable, None),
    };
    let presented = match &frame {
        ClientFrame::Hello(hello) => hello.token.clone(),
        ClientFrame::Command(_) | ClientFrame::Ask(_) | ClientFrame::Monitor(_) => None,
    };
    let standing = WelcomeFacts {
        city: state.city.as_ref(),
        head: state.head.read(),
        epoch: state.epoch,
    };
    let step = state
        .door
        .with_sessions(|sessions, now| {
            let keys = Keys {
                face: &state.face,
                sessions,
                now,
            };
            decide_frame(phase, frame, &keys, standing)
        })
        .unwrap_or_else(|error| SessionStep::Refuse {
            error: Box::new(error),
            close: true,
        });
    (step, presented)
}

async fn seated(seat: &mut Option<Seat>) {
    match seat {
        Some(seat) => seat.ended().await,
        None => std::future::pending().await,
    }
}

struct AnswerTask {
    ask_id: AskId,
    answering: JoinHandle<(Seq, Result<Answer, AxError>)>,
}

impl AnswerTask {
    fn start(answering: Answering, Ask { ask_id, query }: Ask) -> Self {
        Self {
            ask_id,
            answering: tokio::task::spawn_blocking(move || answering(query)),
        }
    }

    async fn finish(&mut self) -> ServerFrame {
        let (as_of, outcome) = match (&mut self.answering).await {
            Ok((as_of, Ok(answer))) => (as_of, AskOutcome::Answer(answer)),
            Ok((as_of, Err(error))) => (as_of, AskOutcome::Refusal(error)),
            Err(_) => (
                Seq::FIRST,
                AskOutcome::Refusal(
                    AxError::failure(
                        AxCode::StorageFatal,
                        "answer a query",
                        "the answering task did not finish",
                    )
                    .with_recovery("ask again; if it repeats, restart the server"),
                ),
            ),
        };
        ServerFrame::Answered(Box::new(Answered {
            ask_id: self.ask_id,
            as_of,
            outcome,
        }))
    }
}

impl Drop for AnswerTask {
    fn drop(&mut self) {
        self.answering.abort();
    }
}

async fn settled(answer: Option<&mut AnswerTask>) -> ServerFrame {
    match answer {
        Some(answer) => answer.finish().await,
        None => std::future::pending().await,
    }
}

type Watching = (Box<dyn Send>, broadcast::Receiver<Sample>);

async fn next_sample(
    watching: &mut Option<Watching>,
) -> Result<Sample, broadcast::error::RecvError> {
    match watching {
        Some((_, samples)) => samples.recv().await,
        None => std::future::pending().await,
    }
}

async fn send(socket: &mut WebSocket, frame: &ServerFrame) -> Result<(), ()> {
    let Ok(text) = serde_json::to_string(frame) else {
        return Err(());
    };
    socket
        .send(Message::Text(text.into()))
        .await
        .map_err(|_| ())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test code")]
mod tests {
    use std::sync::{Arc, Mutex, mpsc};

    use kernel::Seq;

    use crate::answer::{Answer, HistoryRangeAnswer};
    use crate::frames::{Answered, Ask, AskId, AskOutcome, Query, ServerFrame};

    use super::{AnswerTask, settled};

    #[tokio::test]
    async fn the_history_answer_survives_the_live_side_winning_the_wait() {
        let (let_answer, blocked) = mpsc::channel();
        let blocked = Mutex::new(blocked);
        let at = Seq::new(4);
        let view = HistoryRangeAnswer {
            from: at,
            to: at,
            records: Vec::new(),
            next: None,
        };
        let ask_id = AskId(7);
        let returned = view.clone();
        let mut task = AnswerTask::start(
            Arc::new(move |_| {
                blocked.lock().unwrap().recv().unwrap();
                (at, Ok(Answer::HistoryRange(Box::new(returned.clone()))))
            }),
            Ask {
                ask_id,
                query: Query::HistoryRange {
                    from: at,
                    to: at,
                    limit: 1,
                },
            },
        );
        let first = tokio::select! {
            biased;
            frame = settled(Some(&mut task)) => Some(frame),
            () = std::future::ready(()) => None,
        };
        assert!(first.is_none());
        let_answer.send(()).unwrap();
        assert_eq!(
            settled(Some(&mut task)).await,
            ServerFrame::Answered(Box::new(Answered {
                ask_id,
                as_of: at,
                outcome: AskOutcome::Answer(Answer::HistoryRange(Box::new(view))),
            })),
        );
    }
}

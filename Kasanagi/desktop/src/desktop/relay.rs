// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::sync::Arc;

use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::{AppContext as _, ClipboardItem, Context, Entity, Focusable as _, Window};
use kasanagi::group::GroupCard;
use kasanagi::identity::ProjectPublicKey;
use kasanagi::publication::RequestKey;
use kasanagi::relay_client::MailboxClient;
use secrecy::SecretString;

use crate::relay_diagnostic::TransferContext;
use crate::relay_session::{
    ExchangeCard, PageDelivery, RelayOperation, Transfer, TransferKind, verified_peer,
};
use crate::workspace::{Result, project_path};
use crate::{checkpoint_time, publication_time};

use super::Desktop;

mod admission;
pub(crate) use admission::AdmissionCard;

pub(crate) struct RelayPanel {
    pub visible: bool,
    pub state: Option<PageDelivery>,
    pub card: Entity<TextareaState>,
    pub fingerprint: Entity<InputState>,
    pub origin: Entity<InputState>,
    pub capability: Entity<InputState>,
    pub pin: Entity<InputState>,
    pub download_path: Entity<InputState>,
    pub download: Option<DownloadChoice>,
}

pub(crate) struct DownloadChoice {
    author: ProjectPublicKey,
    request: RequestKey,
    pub name: String,
}

#[derive(Clone, Copy)]
pub(crate) enum RelayAction {
    Open(Option<RequestKey>),
    CreateGroup,
    ResumeGroup,
    AttachGroup,
    KeyPackage,
    ApplyCard,
    RecoverAdmission,
    CopyAdmission(AdmissionCard),
    RemoveReader,
    AnswerChallenge,
    Copy(usize),
    Prepare(TransferKind),
    SaveAttachment(ProjectPublicKey, RequestKey),
    ChooseDownloadPath,
    CancelDownload,
    Transfer,
    Close,
}

impl RelayPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Desktop>) -> Self {
        Self {
            visible: false,
            state: None,
            card: cx.new(|cx| TextareaState::new(window, cx).auto_grow(3, 8)),
            fingerprint: cx.new(|cx| InputState::new(window, cx)),
            origin: cx.new(|cx| InputState::new(window, cx).placeholder("https://relay.example")),
            capability: cx.new(|cx| InputState::new(window, cx).masked(true)),
            pin: cx.new(|cx| InputState::new(window, cx)),
            download_path: cx.new(|cx| InputState::new(window, cx)),
            download: None,
        }
    }

    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Desktop>) {
        self.visible = false;
        self.state = None;
        self.download = None;
        self.card
            .update(cx, |field, cx| field.set_value("", window, cx));
        for field in [
            &self.fingerprint,
            &self.origin,
            &self.capability,
            &self.pin,
            &self.download_path,
        ] {
            field.update(cx, |field, cx| field.set_value("", window, cx));
        }
    }

    fn state(&mut self) -> Result<&mut PageDelivery> {
        self.state
            .as_mut()
            .ok_or_else(|| "Open delivery for a page first.".into())
    }
}

impl Desktop {
    pub(super) fn run_relay(
        &mut self,
        action: RelayAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        match action {
            RelayAction::Open(request) => return self.open_delivery(request, window, cx),
            RelayAction::Close => {
                self.relay.visible = false;
                self.relay.state()?.pending = None;
                self.relay.download = None;
                self.relay
                    .card
                    .update(cx, |field, cx| field.set_value("", window, cx));
                window.focus(&self.selected_paragraph, cx);
            }
            RelayAction::Copy(index) => {
                let item = self
                    .relay
                    .state()?
                    .cards
                    .get(index)
                    .ok_or("There is no such card to copy.")?;
                cx.write_to_clipboard(ClipboardItem::new_string(item.value.clone()));
                self.notice("Card copied for the verified device.", false);
            }
            RelayAction::CopyAdmission(card) => return self.copy_admission(card, cx),
            RelayAction::RecoverAdmission => return self.recover_admission(cx),
            RelayAction::Transfer => return self.transfer(window, cx),
            RelayAction::ResumeGroup => return self.resume_group(window, cx),
            RelayAction::Prepare(kind) => return self.prepare_transfer(kind, window, cx),
            RelayAction::SaveAttachment(author, request) => {
                let file = self
                    .relay
                    .state()?
                    .received
                    .iter()
                    .find(|note| note.author == author && note.request == request)
                    .and_then(|note| note.attachment.as_ref())
                    .ok_or("Choose a verified received attachment first.")?;
                self.relay.download = Some(DownloadChoice {
                    author,
                    request,
                    name: file.name.clone(),
                });
                window.focus(&self.relay.download_path.read(cx).focus_handle(cx), cx);
            }
            RelayAction::ChooseDownloadPath => return self.choose_download_path(window, cx),
            RelayAction::CancelDownload => {
                self.relay.download = None;
                self.relay
                    .download_path
                    .update(cx, |field, cx| field.set_value("", window, cx));
            }
            _ => return self.edit_delivery(action, window, cx),
        }
        Ok(())
    }

    fn choose_download_path(&self, window: &Window, cx: &mut Context<Self>) -> Result<()> {
        let file = self
            .relay
            .download
            .as_ref()
            .ok_or("Choose a verified received attachment first.")?;
        let directory = self
            .workspace
            .as_ref()
            .and_then(|project| project.path.parent())
            .ok_or("Open a Project first.")?;
        let pick = cx.prompt_for_new_path(directory, Some(&file.name));
        cx.spawn_in(window, async move |owner, cx| {
            let selection = pick.await;
            let _updated = owner.update_in(cx, |view, window, cx| {
                if view.relay.download.is_none() {
                    return;
                }
                match selection {
                    Ok(Ok(Some(path))) => {
                        if let Some(value) = path.to_str() {
                            view.relay.download_path.update(cx, |field, cx| {
                                field.set_value(value.to_owned(), window, cx)
                            });
                        } else {
                            view.notice(
                                "Choose a destination path that can be displayed as text.",
                                true,
                            );
                        }
                    }
                    Ok(Ok(None)) => (),
                    _ => view.notice(
                        "File picker unavailable. Enter a destination file path.",
                        true,
                    ),
                }
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }

    fn open_delivery(
        &mut self,
        request: Option<RequestKey>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        self.persist_editor(cx)?;
        let workspace = self.workspace.as_ref().ok_or("Open a Project first.")?;
        let page = workspace.page.ok_or("Select a page first.")?;
        let selection = request
            .map(|request| {
                workspace
                    .margin
                    .as_ref()
                    .and_then(|margin| {
                        margin
                            .notes
                            .iter()
                            .find(|note| note.request_key() == request)
                    })
                    .filter(|note| note.author == workspace.device)
                    .map(|note| (request, note.body.clone()))
                    .ok_or("Select one of your published notes first.")
            })
            .transpose()?;
        if self
            .relay
            .state
            .as_ref()
            .is_none_or(|state| state.page != page)
        {
            let (group, attached, local_owner, received) = workspace.with_store(|store| {
                let active = store.group_for_page(page)?;
                let (group, local_owner) = if workspace.cache_only {
                    (active, false)
                } else {
                    let prepared = store.prepared_group_for_page(page)?;
                    let group = prepared.or(active);
                    let local_owner = group
                        .map(|route| store.owns_reader_group(route))
                        .transpose()?
                        .unwrap_or(false);
                    (group, local_owner)
                };
                Ok((
                    group,
                    active.is_some() && active == group,
                    local_owner,
                    store.cached_page_notes(page, 100)?,
                ))
            })?;
            self.relay.clear(window, cx);
            let mut delivery = PageDelivery::new(page, group, attached, local_owner);
            delivery.received = received;
            self.relay.state = Some(delivery);
        }
        self.relay.state()?.selected_note = selection;
        self.relay.visible = true;
        window.focus(&self.audience, cx);
        Ok(())
    }

    fn edit_delivery(
        &mut self,
        action: RelayAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        let workspace = self.workspace.as_ref().ok_or("Open a Project first.")?;
        let card = self.relay.card.read(cx).value();
        let fingerprint = self.relay.fingerprint.read(cx).value();
        let state = self.relay.state()?;
        let message = workspace.with_store(|store| match action {
            RelayAction::CreateGroup => {
                if state.group.is_some() {
                    return Err("The page already has a reader group selected.".into());
                }
                let owner = store.create_page_reader_group(state.page)?;
                state.group = Some(owner.group());
                state.local_owner = true;
                state.owner = Some(owner);
                Ok("Group created. Match page readers to the group before attaching it.")
            }
            RelayAction::AttachGroup => {
                store.attach_page_group(state.page, state.selected_group()?)?;
                state.attached = true;
                Ok("The current reader group is attached to this page.")
            }
            RelayAction::KeyPackage => {
                let package = store.create_reader_key_package()?;
                state.admission_recipient = None;
                state.cards = vec![ExchangeCard::new(
                    "Copy device key package",
                    GroupCard::key_package(&package)?,
                )];
                Ok("Key package prepared for the group owner.")
            }
            RelayAction::ApplyCard => {
                state.apply_card(store, &fingerprint, card.trim())?;
                Ok("Verified reader group card applied.")
            }
            RelayAction::RemoveReader => {
                let peer = verified_peer(store, &fingerprint)?;
                let owner = state
                    .owner
                    .as_mut()
                    .ok_or("Resume ownership before removing a reader.")?;
                let update = store.remove_group_reader(owner, peer)?;
                state.admission_recipient = None;
                state.cards = vec![ExchangeCard::new(
                    "Copy reader removal",
                    GroupCard::commit(&update)?,
                )];
                Ok("Reader removed from the group for its next epoch.")
            }
            RelayAction::AnswerChallenge => {
                let proof = store.answer_checkpoint_exchange(card.trim())?;
                state.admission_recipient = None;
                state.cards = vec![ExchangeCard::new("Copy checkpoint response", proof)];
                Ok("Current checkpoint response prepared.")
            }
            _ => Err("Choose a reader group operation.".into()),
        })?;
        self.relay
            .card
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.notice(message, false);
        Ok(())
    }

    fn resume_group(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let workspace = self.workspace.as_ref().ok_or("Open a Project first.")?;
        let delivery = self.relay.state()?;
        let route = delivery.selected_group()?;
        if let Some(owner) =
            workspace.with_store(|store| Ok(store.resume_initial_group_owner(route)?))?
        {
            delivery.owner = Some(owner);
            self.notice(
                "Initial reader group ownership restored on this device.",
                false,
            );
            return Ok(());
        }
        self.prepare_transfer(TransferKind::OpenGroup, window, cx)
    }

    fn prepare_transfer(
        &mut self,
        kind: TransferKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        if !matches!(kind, TransferKind::OpenGroup) && !self.relay.state()?.attached {
            return Err("Attach the group to this page before starting a delivery action.".into());
        }
        let workspace = self.workspace.as_ref().ok_or("Open a Project first.")?;
        let fingerprint = self.relay.fingerprint.read(cx).value();
        let target = match kind {
            TransferKind::OpenGroup | TransferKind::SaveAttachment => None,
            TransferKind::Fetch | TransferKind::Send => {
                let origin = self.relay.origin.read(cx).value();
                let cap =
                    SecretString::from(self.relay.capability.read(cx).unmask_value().to_string());
                let pin = self.relay.pin.read(cx).value();
                Some(MailboxClient::new(
                    origin.trim(),
                    &cap,
                    (!pin.trim().is_empty()).then(|| pin.trim()),
                )?)
            }
        };
        let download = if matches!(kind, TransferKind::SaveAttachment) {
            let file = self
                .relay
                .download
                .as_ref()
                .ok_or("Choose a verified received attachment first.")?;
            Some((
                file.author,
                file.request,
                project_path(&self.relay.download_path.read(cx).value())?,
            ))
        } else {
            None
        };
        let state = self.relay.state()?;
        let group = state.selected_group()?;
        let operation = match (kind, target) {
            (TransferKind::OpenGroup, _) => RelayOperation::OpenGroup,
            (TransferKind::Send, Some(client)) => {
                let request = state
                    .selected_note
                    .as_ref()
                    .ok_or("Select a published note to deliver.")?
                    .0;
                RelayOperation::Send(client, request)
            }
            (TransferKind::Fetch, Some(client)) => RelayOperation::Fetch(client, state.cursor),
            (TransferKind::SaveAttachment, _) => {
                let (author, request, path) =
                    download.ok_or("Choose a verified received attachment first.")?;
                RelayOperation::SaveAttachment(author, request, path)
            }
            _ => return Err("Configure the relay before requesting delivery.".into()),
        };
        let (peer, card) = workspace.with_store(|store| {
            let verified = verified_peer(store, &fingerprint)?;
            Ok(store.prepare_checkpoint_exchange(group, verified, publication_time()?)?)
        })?;
        state.admission_recipient = None;
        state.pending = Some(Transfer {
            group,
            page: state.page,
            peer,
            operation,
        });
        state.cards = vec![ExchangeCard::new("Copy checkpoint request", card)];
        self.relay
            .card
            .update(cx, |field, cx| field.set_value("", window, cx));
        window.focus(&self.relay.card.read(cx).focus_handle(cx), cx);
        Ok(())
    }

    fn transfer(&mut self, window: &Window, cx: &mut Context<Self>) -> Result<()> {
        let response = self.relay.card.read(cx).value().trim().to_owned();
        if response.is_empty() {
            return Err("Paste the verified peer’s checkpoint response.".into());
        }
        let workspace = self.workspace.as_ref().ok_or("Open a Project first.")?;
        let store = Arc::clone(&workspace.store);
        let state = self.relay.state()?;
        let pending = state
            .pending
            .take()
            .ok_or("Prepare a current checkpoint first.")?;
        state.cards.clear();
        let context = TransferContext::for_operation(&pending.operation);
        self.opening = true;
        self.notice(
            "Verifying the checkpoint and applying the approved operation…",
            false,
        );
        let work = cx.background_spawn(async move {
            let result: Result<_> = pending
                .perform(&response, &store, checkpoint_time)
                .map_err(|cause| context.fail(cause).into());
            result
        });
        cx.spawn_in(window, async move |owner, cx| {
            let result = work.await;
            let _updated = owner.update_in(cx, |view, window, cx| {
                view.opening = false;
                match result.and_then(|receipt| Ok(view.relay.state()?.record(receipt))) {
                    Ok(message) => view.notice(message, false),
                    Err(error) => view.notice(error.to_string(), true),
                }
                view.relay
                    .card
                    .update(cx, |field, cx| field.set_value("", window, cx));
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }
}

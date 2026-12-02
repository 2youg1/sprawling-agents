// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::ops::Deref;
use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};

use accounting::views::{Published, Views};
use kernel::{AxError, Seq};

pub(crate) struct ViewPublication {
    views: Published,
    returned: Arc<Returned>,
}

#[derive(Default)]
struct Returned {
    checking: Mutex<()>,
    changed: Condvar,
}

pub(crate) struct ReadSnapshot {
    view: Arc<Views>,
    _notify_after_view: Notify,
}

struct Notify(Arc<Returned>);

impl Deref for ReadSnapshot {
    type Target = Views;

    fn deref(&self) -> &Views {
        &self.view
    }
}

impl Drop for Notify {
    fn drop(&mut self) {
        let _checking = self
            .0
            .checking
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.0.changed.notify_one();
    }
}

impl ViewPublication {
    pub(crate) fn new(views: Views) -> Self {
        Self {
            views: Published::new(views),
            returned: Arc::default(),
        }
    }

    pub(crate) fn snapshot(&self) -> ReadSnapshot {
        ReadSnapshot {
            view: self.views.snapshot(),
            _notify_after_view: Notify(Arc::clone(&self.returned)),
        }
    }

    pub(crate) fn answer(&self, query: &wire::Query) -> (Seq, Result<wire::Answer, AxError>) {
        let snapshot = self.snapshot();
        let (as_of, prepared) = snapshot.prepare_at(query);
        drop(snapshot);
        (as_of, prepared.answer())
    }

    pub(super) fn publish(&self, latest: Arc<Views>) -> Arc<Views> {
        self.views.replace(latest)
    }

    pub(super) fn copy_current(&self) -> Arc<Views> {
        Arc::new(self.views.snapshot().as_ref().clone())
    }
}

#[derive(Default)]
pub(super) struct Reserve {
    older: Weak<Views>,
}

pub(super) enum Spare {
    Returned(Arc<Views>),
    InReserve,
}

impl Reserve {
    pub(super) fn reclaim(
        &mut self,
        published: &ViewPublication,
        mut retired: Arc<Views>,
    ) -> Spare {
        if Arc::get_mut(&mut retired).is_some() {
            return Spare::Returned(retired);
        }
        let signal = &published.returned;
        let mut checking = signal
            .checking
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        loop {
            if Arc::get_mut(&mut retired).is_some() {
                return Spare::Returned(retired);
            }
            if self.older.strong_count() == 0 {
                self.older = Arc::downgrade(&retired);
                return Spare::InReserve;
            }
            checking = signal
                .changed
                .wait(checking)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

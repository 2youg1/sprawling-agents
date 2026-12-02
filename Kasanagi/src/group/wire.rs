// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use openmls::prelude::{ContentType, ProtocolMessage, WireFormat};

use crate::publication::RequestKey;

use super::{GROUP_BYTES, GroupError, GroupRef, decode};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WireEnvelope {
    group: GroupRef,
    request: RequestKey,
    bytes: Vec<u8>,
}

impl WireEnvelope {
    pub fn from_ciphertext(
        group: GroupRef,
        request: RequestKey,
        bytes: Vec<u8>,
    ) -> Result<Self, GroupError> {
        let protocol = private_protocol(&bytes)?;
        check_group(&protocol, group)?;
        Ok(Self {
            group,
            request,
            bytes,
        })
    }

    pub(crate) fn from_mailbox(
        group: GroupRef,
        request: RequestKey,
        bytes: Vec<u8>,
    ) -> Result<Option<Self>, GroupError> {
        let protocol = private_protocol(&bytes)?;
        check_kind(&protocol, ContentType::Application)?;
        Ok(
            (protocol.group_id().as_slice() == group.id).then_some(Self {
                group,
                request,
                bytes,
            }),
        )
    }

    pub fn group(&self) -> GroupRef {
        self.group
    }

    pub fn request(&self) -> RequestKey {
        self.request
    }

    pub fn ciphertext(&self) -> &[u8] {
        &self.bytes
    }

    pub(super) fn application(&self) -> Result<ProtocolMessage, GroupError> {
        let protocol = private_protocol(&self.bytes)?;
        check_kind(&protocol, ContentType::Application)?;
        check_group(&protocol, self.group)?;
        Ok(protocol)
    }
}

pub(super) fn commit_protocol(
    group: GroupRef,
    bytes: &[u8],
) -> Result<ProtocolMessage, GroupError> {
    let protocol = private_protocol(bytes)?;
    check_kind(&protocol, ContentType::Commit)?;
    check_group(&protocol, group)?;
    Ok(protocol)
}

fn private_protocol(bytes: &[u8]) -> Result<ProtocolMessage, GroupError> {
    let protocol = decode(bytes)?
        .try_into_protocol_message()
        .map_err(|_| GroupError::InvalidWire)?;
    if protocol.wire_format() != WireFormat::PrivateMessage
        || protocol.group_id().as_slice().len() != GROUP_BYTES
    {
        return Err(GroupError::InvalidWire);
    }
    Ok(protocol)
}

fn check_group(protocol: &ProtocolMessage, group: GroupRef) -> Result<(), GroupError> {
    if protocol.group_id().as_slice() != group.id {
        return Err(GroupError::InvalidWire);
    }
    Ok(())
}

fn check_kind(protocol: &ProtocolMessage, kind: ContentType) -> Result<(), GroupError> {
    if protocol.content_type() != kind {
        return Err(GroupError::InvalidWire);
    }
    Ok(())
}

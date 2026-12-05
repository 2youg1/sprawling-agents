// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(test)]

use crate::worker::fixture::{fake_openai, worker_with_provider};

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(32))]
    #[test]
    fn account_submission_traces_preserve_explicit_authority(
        updates in proptest::collection::vec(
            (proptest::option::of(1usize..5), proptest::bool::ANY, proptest::bool::ANY),
            0..12,
        ),
    ) {
        use kernel::{IdemKey, RunId, Seq, ServerLabel};
        let dir = tempfile::tempdir().unwrap();
        let report = crate::worker::fixture::init_city(dir.path()).unwrap();
        let (base_url, provider) = fake_openai(&["m-1"], vec![]);
        let mut worker = worker_with_provider(dir.path(), &base_url, "m-1").unwrap();
        let accounts = |count: usize| (0..count).map(|index| {
            kernel::event::record::ProviderAccount {
                id: ServerLabel::parse(&format!("account{index}")).unwrap(),
                reference: None,
                header: None,
            }
        }).collect::<Vec<_>>();
        let mut held = Some(accounts(1));
        let command = |incoming, secret, header, marker: &[u8]| wire::Command::AttachEndpoint {
            name: wire::ProviderName::parse("house").unwrap(),
            base_url: base_url.clone(),
            dialect: kernel::DialectKind::OpenAi,
            secret,
            auth_header: header,
            admit: vec!["m-1".to_owned()],
            named: Vec::new(),
            tuning: wire::EndpointTuning { accounts: incoming, ..Default::default() },
            idem: IdemKey::derive(&RunId::CITY, Seq::FIRST, marker),
        };
        worker.handle(command(held.clone(), None, None, b"migrate")).unwrap();
        for (index, (incoming, secret, header)) in updates.into_iter().enumerate() {
            let incoming = incoming.map(accounts);
            let before = serde_json::to_value(&worker.credentials.book).unwrap();
            let calls = provider.exchanges().len();
            let ledger = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
            let result = worker.handle(command(
                incoming.clone(),
                secret.then(|| "secret:fixture/c".to_owned()),
                header.then(|| "X-Legacy".to_owned()),
                format!("update-{index}").as_bytes(),
            ));
            if secret || header {
                proptest::prop_assert_eq!(*result.unwrap_err().code(), kernel::AxCode::ConfigInvalid);
                proptest::prop_assert_eq!(serde_json::to_value(&worker.credentials.book).unwrap(), before);
                proptest::prop_assert_eq!(provider.exchanges().len(), calls);
                proptest::prop_assert_eq!(
                    runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap().raw_lines().to_vec(),
                    ledger.raw_lines(),
                );
            } else {
                result.unwrap();
                held = incoming.or(held);
            }
            let actual = worker.credentials.book.endpoints().find(|endpoint| endpoint.name == "house")
                .unwrap().tuning.accounts.clone();
            proptest::prop_assert_eq!(&actual, &held);
            proptest::prop_assert!(actual.is_some());
        }
    }
}

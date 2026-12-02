// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn oversized_tool_replies_preserve_the_authorized_session() {
    let directory = tempfile::tempdir().expect("temporary Project");
    let trust = LocalProjectTrust::in_test_directory(&directory.path().join("trust"))
        .expect("independent Project trust");
    let (mut store, small) = project(
        &directory.path().join("notes.db"),
        "Reviewed plan",
        "Short paragraph",
        &trust,
    );
    let body = format!("Retained original text: {}", "\"".repeat(132 * 1024));
    let plan = store.create_plan(&body).expect("existing long plan title");
    let page = store
        .create_page(plan.id, "Long passage", [store.device()].into())
        .expect("private page");
    let large = store
        .add_paragraph(page.id, &body)
        .expect("existing long paragraph")
        .anchor;
    let now = publication_time().expect("trusted clock");
    let scope = GrantScope {
        holder: AgentId(1),
        task: TaskId(1),
        reviewer: store.device(),
        sources: vec![small, large],
        actions: [
            CapabilityAction::PlanList,
            CapabilityAction::ParagraphGet,
            CapabilityAction::DraftCreate,
        ]
        .into(),
        discussion: None,
        child: None,
        expires_at: PublicationTime(now.0.saturating_add(90)),
    };
    let capability = issue_capability(&mut store, scope, now).expect("issue signed grant");
    let trusted = Arc::new(Mutex::new(store));
    let broker = Broker::start(CapabilitySession::open(Arc::clone(&trusted), capability))
        .expect("start private broker");
    let client = Client::open(&broker.invitation()).expect("attach to the verified broker");
    let mut session = Session {
        phase: Phase::Ready,
        broker: Some(client),
    };

    let large_reply = call(&mut session, 1, "paragraph_get", selector(large));
    let long_plan = call(&mut session, 2, "plan_list", json!({}));
    for (reply, id) in [(&large_reply, 1), (&long_plan, 2)] {
        assert_eq!(reply.get("id"), Some(&json!(id)));
        assert_eq!(reply.pointer("/result/isError"), Some(&json!(true)));
        assert_eq!(
            structured(reply).get("code"),
            Some(&json!("E_BROKER_RESPONSE_TOO_LARGE"))
        );
        assert!(
            structured(reply)
                .get("recovery")
                .is_some_and(Value::is_string)
        );
        assert!(!reply.to_string().contains("Retained original text"));
    }

    let list = request(&mut session, 3, "tools/list", json!({}));
    assert_eq!(
        list.pointer("/result/tools")
            .and_then(Value::as_array)
            .expect("real tools")
            .len(),
        3
    );
    let selected = call(&mut session, 4, "paragraph_get", selector(small));
    assert_eq!(
        structured(&selected).get("body"),
        Some(&json!("Short paragraph"))
    );

    let mut draft = selector(small);
    let arguments = draft.as_object_mut().expect("draft input fields");
    arguments.insert("request_key".into(), json!(format!("{:032x}", 1)));
    arguments.insert("body".into(), json!("One short draft"));
    let saved = call(&mut session, 5, "draft_create", draft.clone());
    let replayed = call(&mut session, 6, "draft_create", draft);
    assert!(
        structured(&saved)
            .get("receipt")
            .is_some_and(Value::is_string)
    );
    assert_eq!(
        structured(&saved).get("receipt"),
        structured(&replayed).get("receipt")
    );
    assert_eq!(structured(&replayed).get("replayed"), Some(&json!(true)));
    assert_eq!(
        structured(&call(&mut session, 7, "paragraph_get", selector(small))).get("body"),
        Some(&json!("Short paragraph"))
    );

    broker.shutdown().expect("close the authorized broker");
    let store = trusted.lock().expect("trusted Project lock");
    assert_eq!(
        store.get_paragraph(large).expect("stored passage").body,
        body
    );
    let drafts = store.list_drafts(small).expect("durable drafts");
    assert_eq!(drafts.len(), 1);
    assert_eq!(
        drafts.first().map(|draft| draft.body.as_str()),
        Some("One short draft")
    );
}

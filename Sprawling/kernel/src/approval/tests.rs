// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

const DELEGATE: &str = "judge@b.1";
const BYSTANDER: &str = "other@b.9";

fn question(actor: &str) -> ApprovalItem {
    ApprovalItem {
        id: ApprovalId::new("item-1").unwrap(),
        actor: actor.into(),
        action_desc: "which of the two schemas should the importer read".into(),
        artifact: Locator::parse(&format!("cas:b3-{}", "ef".repeat(32))).unwrap(),
        cluster_key: ClusterKey {
            class: ApprovalClass::Question,
            detail: "importer:schema".into(),
        },
        created: TimeMs::new(1_000),
        tainted: false,
    }
}

fn resident(name: &str) -> ResidentId {
    ResidentId::new(name).unwrap()
}

#[derive(Debug, Clone, Copy)]
enum Who {
    Person,
    TheDelegate,
    SomebodyElse,
}

fn answerer(who: Who) -> Answerer {
    match who {
        Who::Person => Answerer::Human,
        Who::TheDelegate => Answerer::Resident(resident(DELEGATE)),
        Who::SomebodyElse => Answerer::Resident(resident(BYSTANDER)),
    }
}

#[test]
fn the_answer_table_holds_row_by_row() {
    let delegated = Autonomy::Delegate(resident(DELEGATE));
    let table: [(&Autonomy, Who, &str, AnswerVerdict); 12] = [
        (&Autonomy::Owner, Who::Person, DELEGATE, AnswerVerdict::May),
        (&Autonomy::Owner, Who::Person, BYSTANDER, AnswerVerdict::May),
        (&delegated, Who::Person, DELEGATE, AnswerVerdict::May),
        (&delegated, Who::Person, BYSTANDER, AnswerVerdict::May),
        (
            &Autonomy::Owner,
            Who::TheDelegate,
            BYSTANDER,
            AnswerVerdict::NotTheDelegate,
        ),
        (
            &Autonomy::Owner,
            Who::TheDelegate,
            DELEGATE,
            AnswerVerdict::NotTheDelegate,
        ),
        (
            &Autonomy::Owner,
            Who::SomebodyElse,
            DELEGATE,
            AnswerVerdict::NotTheDelegate,
        ),
        (
            &Autonomy::Owner,
            Who::SomebodyElse,
            BYSTANDER,
            AnswerVerdict::NotTheDelegate,
        ),
        (&delegated, Who::TheDelegate, BYSTANDER, AnswerVerdict::May),
        (
            &delegated,
            Who::SomebodyElse,
            DELEGATE,
            AnswerVerdict::NotTheDelegate,
        ),
        (
            &delegated,
            Who::SomebodyElse,
            BYSTANDER,
            AnswerVerdict::NotTheDelegate,
        ),
        (
            &delegated,
            Who::TheDelegate,
            DELEGATE,
            AnswerVerdict::SelfApprovalBarred,
        ),
    ];
    for (autonomy, who, actor, expected) in table {
        assert_eq!(
            may_answer(autonomy, &question(actor), &answerer(who)),
            expected,
            "autonomy {autonomy:?}, answerer {who:?}, raised by {actor}"
        );
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn prompt_documents_restore_the_default_and_refuse_a_step_out_of_place() {
    let dir = tempfile::tempdir().unwrap();
    let mayor = PromptDocument::Shipped(Shipped::Mayor);
    let path = mayor.path(dir.path()).unwrap();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "my own persona\n").unwrap();

    put_prompt(
        dir.path(),
        &mayor,
        B3Hash::digest(b"my own persona\n"),
        PromptStep::Restore,
    )
    .unwrap();
    assert_eq!(
        crate::defaults::standing(Shipped::Mayor, Some(&std::fs::read(&path).unwrap())),
        crate::defaults::CopyStanding::Current
    );

    let refused =
        put_prompt(dir.path(), &mayor, B3Hash::digest(b""), PromptStep::Inherit).unwrap_err();
    assert_eq!(refused.code(), &AxCode::InvalidArgs);
}

#[test]
fn a_model_id_with_a_slash_is_one_note_the_list_reads_back() {
    let dir = tempfile::tempdir().unwrap();
    let doc = PromptDocument::ModelNote {
        building: None,
        provider: "gateway".to_owned(),
        model: "vendor/m-3".to_owned(),
    };
    let at = model_note_at(None, "gateway", "vendor/m-3").unwrap();
    let path = dir.path().join(at.as_str());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "note").unwrap();

    assert_eq!(
        (
            PromptDocument::of(&at),
            model_notes(dir.path(), None).unwrap()
        ),
        (
            Some(doc),
            vec![("gateway".to_owned(), "vendor/m-3".to_owned())]
        )
    );
}

#[cfg(unix)]
#[test]
fn linked_notes_are_listed_as_the_freeze_reads_them() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let elsewhere = dir.path().join("elsewhere");
    std::fs::create_dir_all(elsewhere.join("vendor")).unwrap();
    std::fs::write(elsewhere.join("m-1.md"), "note").unwrap();
    std::fs::write(elsewhere.join("vendor/m-2.md"), "note").unwrap();
    let models = dir.path().join(RESERVED_PREFIX).join(MODELS_DIR);
    std::fs::create_dir_all(models.join("local")).unwrap();
    symlink(elsewhere.join("m-1.md"), models.join("local/m-1.md")).unwrap();
    symlink(models.join("local"), models.join("local/again")).unwrap();
    symlink(&elsewhere, models.join("gateway")).unwrap();

    assert_eq!(
        model_notes(dir.path(), None).unwrap(),
        vec![
            ("gateway".to_owned(), "m-1".to_owned()),
            ("gateway".to_owned(), "vendor/m-2".to_owned()),
            ("local".to_owned(), "m-1".to_owned()),
        ]
    );
}

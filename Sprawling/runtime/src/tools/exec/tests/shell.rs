// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn a_shell_line_under_a_missing_pwsh_is_refused_by_name_not_run_by_cmd() {
    let chamber = tempfile::tempdir().unwrap();
    let tool = ExecTool::new(
        ExecSetup {
            shell: Shell::Missing {
                asked: kernel::Interpreter::Pwsh,
            },
            ..setup(chamber.path(), None, None)
        },
        patient(),
    )
    .unwrap();
    let Err(err) = tool.invoke(&call_at(command("echo hi"), "host")) else {
        panic!("a missing pwsh refuses rather than running the line elsewhere");
    };
    assert_eq!(*err.code(), AxCode::ToolUnavailable);
    assert!(err.subject().contains("pwsh 7"), "{}", err.subject());
    assert!(
        err.recovery().contains("interpreter = \"system\""),
        "{}",
        err.recovery()
    );
}

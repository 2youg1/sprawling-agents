// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kasanagi::stdio;
use std::process::ExitCode;

fn main() -> ExitCode {
    if std::env::args_os().nth(1).is_some() {
        return ExitCode::FAILURE;
    }
    match stdio::serve_process() {
        Ok(()) => ExitCode::SUCCESS,
        Err(_io_error) => ExitCode::FAILURE,
    }
}

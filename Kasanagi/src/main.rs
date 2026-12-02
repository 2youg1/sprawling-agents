// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kasanagi::stdio;
use std::io::{self, Write};
use std::process::ExitCode;

const HELP: &str = "\
Kasanagi Project collaboration

Usage
  kusanagi         Start the MCP server on stdin and stdout.
  kusanagi --help  Show this guide.

In the Kasanagi desktop, choose a Project file and enter its passphrase there.
Use Create Project for a new file or Open Project for an existing file.
See Kasanagi/desktop/README.md in the source tree for desktop setup.

Configure your MCP client to launch kusanagi with an empty argument list.
The desktop grants access to selected material. Without a desktop-authorized
Project session, tools/list returns no tools.
";

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let result = match (arguments.next(), arguments.next()) {
        (None, None) => stdio::serve_process(),
        (Some(option), None) if option == "--help" => {
            io::stdout().lock().write_all(HELP.as_bytes())
        }
        _ => return ExitCode::FAILURE,
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(_io_error) => ExitCode::FAILURE,
    }
}

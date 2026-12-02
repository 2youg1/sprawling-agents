// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const { spawnSync } = require('node:child_process');
const { constants } = require('node:os');
const { name, optionalDependencies } = require('./package.json');

const platform = `${process.platform}-${process.arch}`;
const dependency = `${name}-${platform}`;
if (!Object.hasOwn(optionalDependencies, dependency)) {
  console.error(`kusanagi has no prebuilt MCP server for ${platform}.`);
  process.exit(1);
}

const filename = process.platform === 'win32' ? 'kusanagi.exe' : 'kusanagi';
let executable;
try {
  executable = require.resolve(`${dependency}/bin/${filename}`);
} catch {
  console.error(`Missing ${dependency}. Reinstall with npm install --include=optional.`);
  process.exit(1);
}

const child = spawnSync(executable, process.argv.slice(2), { stdio: 'inherit' });
if (child.error) {
  console.error(`Could not start the kusanagi MCP server: ${child.error.message}`);
  process.exit(1);
}
process.exit(child.signal ? 128 + (constants.signals[child.signal] ?? 0) : (child.status ?? 1));

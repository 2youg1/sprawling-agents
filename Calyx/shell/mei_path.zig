// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");
const builtin = @import("builtin");

pub const Error = error{BufferTooSmall};

pub fn resolve(
    mei_bin: ?[]const u8,
    sibling: ?[]const u8,
    sibling_exists: bool,
    into: []u8,
) Error![]u8 {
    if (mei_bin) |bin| {
        if (bin.len > 0) return write(into, bin);
    }
    if (sibling_exists) {
        if (sibling) |path| return write(into, path);
    }
    return write(into, "mei");
}

pub fn siblingName() []const u8 {
    return if (builtin.os.tag == .windows) "mei.exe" else "mei";
}

fn write(into: []u8, value: []const u8) Error![]u8 {
    if (into.len < value.len) return error.BufferTooSmall;
    @memcpy(into[0..value.len], value);
    return into[0..value.len];
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");

pub const Buffer = [32]u8;

pub fn clock(buffer: *Buffer, seconds: u32) []const u8 {
    const s = seconds % 86_400;
    return std.fmt.bufPrint(buffer, "{d:0>2}:{d:0>2}:{d:0>2}", .{ s / 3600, s % 3600 / 60, s % 60 }) catch buffer[0..0];
}

pub fn took(buffer: *Buffer, micros: u64) []const u8 {
    const shown = if (micros < 1_000)
        std.fmt.bufPrint(buffer, "{d} µs", .{micros})
    else if (micros < 100_000)
        std.fmt.bufPrint(buffer, "{d}.{d} ms", .{ micros / 1_000, micros % 1_000 / 100 })
    else if (micros < 1_000_000)
        std.fmt.bufPrint(buffer, "{d} ms", .{micros / 1_000})
    else if (micros < 60_000_000)
        std.fmt.bufPrint(buffer, "{d}.{d} s", .{ micros / 1_000_000, micros % 1_000_000 / 100_000 })
    else
        std.fmt.bufPrint(buffer, "{d} m {d} s", .{ micros / 60_000_000, micros % 60_000_000 / 1_000_000 });
    return shown catch buffer[0..0];
}

pub fn span(buffer: *Buffer, seconds: u64) []const u8 {
    const shown = if (seconds < 60)
        std.fmt.bufPrint(buffer, "{d} s", .{seconds})
    else if (seconds < 3_600)
        std.fmt.bufPrint(buffer, "{d} m {d} s", .{ seconds / 60, seconds % 60 })
    else
        std.fmt.bufPrint(buffer, "{d} h {d} m", .{ seconds / 3_600, seconds % 3_600 / 60 });
    return shown catch buffer[0..0];
}

pub fn count(buffer: *Buffer, n: u64) []const u8 {
    var digits: [20]u8 = undefined;
    const plain = std.fmt.bufPrint(&digits, "{d}", .{n}) catch return buffer[0..0];
    var at: usize = 0;
    for (plain, 0..) |digit, index| {
        if (index > 0 and (plain.len - index) % 3 == 0) {
            buffer[at] = ',';
            at += 1;
        }
        buffer[at] = digit;
        at += 1;
    }
    return buffer[0..at];
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");

pub const replacement = "\u{FFFD}";

pub const Char = struct {
    cp: u21,
    len: usize,
    shown: []const u8,
    columns: usize,
};

pub fn char(bytes: []const u8, at: usize) Char {
    const n = sequenceLength(bytes[at]) orelse return unreadable();
    if (at + n > bytes.len) return unreadable();
    const slice = bytes[at .. at + n];
    const cp = std.unicode.utf8Decode(slice) catch return unreadable();
    if (isControl(cp)) return .{ .cp = 0xFFFD, .len = n, .shown = replacement, .columns = 1 };
    return .{ .cp = cp, .len = n, .shown = slice, .columns = columns(cp) };
}

fn sequenceLength(lead: u8) ?usize {
    if (lead < 0x80) return 1;
    if (lead & 0xE0 == 0xC0) return 2;
    if (lead & 0xF0 == 0xE0) return 3;
    if (lead & 0xF8 == 0xF0) return 4;
    return null;
}

fn unreadable() Char {
    return .{ .cp = 0xFFFD, .len = 1, .shown = replacement, .columns = 1 };
}

fn isControl(cp: u21) bool {
    return cp < 0x20 or cp == 0x7F or (cp >= 0x80 and cp < 0xA0);
}

pub fn columns(cp: u21) usize {
    return switch (cp) {
        0x0300...0x036F, 0x1AB0...0x1AFF, 0x1DC0...0x1DFF, 0x200B...0x200F, 0x20D0...0x20FF, 0xFE00...0xFE0F, 0xFE20...0xFE2F => 0,
        0x1100...0x115F, 0x2E80...0x303E, 0x3041...0x33FF, 0x3400...0x4DBF, 0x4E00...0x9FFF, 0xA000...0xA4CF, 0xAC00...0xD7A3, 0xF900...0xFAFF, 0xFE30...0xFE4F, 0xFF00...0xFF60, 0xFFE0...0xFFE6, 0x1F300...0x1F64F, 0x1F680...0x1F6FF, 0x1F900...0x1F9FF, 0x20000...0x3FFFD => 2,
        else => 1,
    };
}

pub fn width(bytes: []const u8) usize {
    var at: usize = 0;
    var total: usize = 0;
    while (at < bytes.len) {
        const c = char(bytes, at);
        total += c.columns;
        at += c.len;
    }
    return total;
}

test "a cut UTF-8 sequence is one replacement character" {
    const c = char("\xe4\xb8", 0);
    try std.testing.expectEqual(@as(usize, 1), c.len);
    try std.testing.expectEqualStrings(replacement, c.shown);
}

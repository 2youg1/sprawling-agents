// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");
const part = @import("part.zig");
const scene = @import("scene.zig");
const paint = @import("paint.zig");
const transcript = @import("transcript.zig");
const live = @import("live.zig");
const Grid = @import("grid.zig").Grid;

pub const Error = transcript.Error;

pub const Left = struct { cursor_row: usize };

pub fn inline_frame(out: *std.Io.Writer, r: *scene.Reader) Error!Left {
    const columns = try r.short();
    const rows = try r.short();
    const erase = try r.short();
    const before = try r.byte();
    const entries = try r.word();
    try out.writeAll("\x1b[?2026h\x1b[?25l");
    if (erase > 0) try out.print("\x1b[{d}A", .{erase});
    try out.writeAll("\r\x1b[J");
    var p = paint.Painter.init(out, columns);
    const grid = Grid.of(&p);
    var previous: ?part.Part = std.enums.fromInt(part.Part, before);
    for (0..entries) |_| {
        const tag = try r.tag();
        if (transcript.spaced(previous, tag)) try p.end();
        try transcript.entry(&p, r, tag, grid);
        previous = tag;
    }
    var left: Left = .{ .cursor_row = 0 };
    if (!r.done()) {
        const height = try liveHeight(&p, r);
        const top = if (height <= rows) @as(usize, rows) - height else p.row;
        if (height <= rows) {
            for (1..height) |_| try out.writeAll("\r\n");
            try out.print("\x1b[{d};1H", .{top + 1});
        }
        p = paint.Painter.init(out, columns);
        p.row = top;
        const cursor = try live.region(&p, r, Grid.of(&p));
        const up = p.row - cursor.row;
        if (up > 0) try out.print("\x1b[{d}A", .{up});
        try out.print("\x1b[{d}G", .{cursor.column + 1});
        left.cursor_row = cursor.row - top;
    }
    try out.writeAll("\x1b[?25h\x1b[?2026l");
    return left;
}

fn liveHeight(p: *paint.Painter, r: *scene.Reader) Error!usize {
    const out = p.out;
    const written = out.end;
    const unread = r.*;
    var trial = paint.Painter.init(out, p.limit + 1);
    _ = try live.region(&trial, r, Grid.of(&trial));
    out.end = written;
    r.* = unread;
    return trial.row + 1;
}

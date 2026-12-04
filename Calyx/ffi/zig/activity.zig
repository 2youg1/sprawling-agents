// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");
const paint = @import("paint.zig");

pub const Phase = enum { thinking, running, done, failed };
pub const ending_ms = 1000;
pub const hold_ms = 250;
const gather_ms = 650;
const work_ms = 2600;
const width = 22;
pub const height = 3;
const center = 1;

const Cell = struct { glyph: u21 = ' ', faint: bool = false };
const Field = [height][width]Cell;
const blank: Field = @splat(@splat(.{}));

pub const Area = struct {
    rows: usize,
    columns: usize,

    fn firstRow(self: Area) usize {
        return if (self.rows == height) 0 else center;
    }

    pub fn labelRow(self: Area) usize {
        return center - self.firstRow();
    }
};

pub const Mark = struct { point: paint.Point, area: Area, image: bool = false };

const Time = struct { now: u64, age: u64, worked: u64, still: bool };

pub const Visual = struct {
    phase: Phase,
    field: Field,
    time: Time,

    pub fn sample(phase: Phase, now: u64, age: u64, worked: u64, still: bool) Visual {
        return .{ .phase = phase, .time = .{ .now = now, .age = age, .worked = worked, .still = still }, .field = switch (phase) {
            .thinking => waves(if (still) 0 else now),
            .running => if (still) strokes(0) else running(now, age),
            .done, .failed => if (still) settled(phase) else ending(phase, now, age, worked),
        } };
    }

    pub fn drawRow(self: Visual, p: *paint.Painter, area: Area, row: usize) paint.Error!void {
        for (self.field[area.firstRow() + row][width - area.columns ..]) |cell| {
            var utf8: [4]u8 = undefined;
            const count = std.unicode.utf8Encode(cell.glyph, &utf8) catch unreachable;
            try p.cut(if (cell.faint) .faint else .plain, utf8[0..count], 1);
        }
    }

    pub fn patch(self: Visual, out: *std.Io.Writer, mark: Mark, before: Visual) paint.Error!bool {
        const area = mark.area;
        var changed = false;
        for (0..area.rows) |row| {
            const field_row = area.firstRow() + row;
            const offset = width - area.columns;
            const after_row = self.field[field_row][offset..];
            const before_row = before.field[field_row][offset..];
            const row_changed = for (after_row, before_row) |after, previous| {
                if (!std.meta.eql(after, previous)) break true;
            } else false;
            if (!row_changed) continue;
            if (!changed) try out.writeAll("\x1b[?2026h\x1b7");
            changed = true;
            try out.print("\x1b[0m\x1b[{d};{d}H", .{ mark.point.row + row + 1, mark.point.column + 1 });
            var p = paint.Painter.meiFrame(out, area.columns + 1);
            try self.drawRow(&p, area, row);
        }
        if (changed) try out.writeAll("\x1b[0m\x1b8\x1b[?2026l");
        return changed;
    }
};

pub fn fieldColumns(room: usize, label: usize) usize {
    return @min(width, @min(room, @max(1, room -| (label + 2))));
}

const Layer = struct { period: u64, phase: f32, level: f32, reach: f32 };
const layers = [_]Layer{
    .{ .period = 9000, .phase = 0.18, .level = 1.1, .reach = 1.8 },
    .{ .period = 7500, .phase = 0.32, .level = 1.6, .reach = 2.8 },
    .{ .period = 6200, .phase = 0.55, .level = 2.2, .reach = 3.2 },
};

fn waves(now: u64) Field {
    var field = blank;
    for (0..width) |column| {
        const layer_index = column % layers.len;
        const layer = layers[layer_index];
        const across = (@as(f32, @floatFromInt(column)) + 0.5) / width;
        const time = @as(f32, @floatFromInt(now % layer.period)) / @as(f32, @floatFromInt(layer.period));
        const swell = @sin((across * 1.2 + layer.phase - time) * (2 * std.math.pi));
        const taper = @sin(across * std.math.pi);
        const crest = @max(0, layer.level + swell * (0.6 + taper * 1.2));
        const top: usize = @intFromFloat(@round(crest));
        const bottom: usize = @intFromFloat(@min(6, @round(crest + 1 + layer.reach * taper)));
        for (0..height) |row| {
            const upper = row * 2 >= top and row * 2 < bottom;
            const lower = row * 2 + 1 >= top and row * 2 + 1 < bottom;
            const glyph: u21 = if (upper and lower)
                (if (layer_index == 0) '╎' else '│')
            else if (upper)
                '╵'
            else if (lower)
                '╷'
            else
                ' ';
            field[row][column] = .{ .glyph = glyph, .faint = glyph != ' ' and (layer_index < 2 or taper < 0.5) };
        }
    }
    return field;
}

fn running(now: u64, age: u64) Field {
    if (age >= gather_ms) return strokes(age - gather_ms);
    var field = waves(now);
    const remain: usize = @intCast((gather_ms - age) * width / gather_ms);
    for (&field) |*row| for (row[0 .. width - remain]) |*cell| {
        cell.* = .{};
    };
    if (age >= gather_ms / 2) {
        const pair = strokes(0);
        field[center][width - 2 ..].* = pair[center][width - 2 ..].*;
    }
    return field;
}

fn strokes(age: u64) Field {
    var field = blank;
    const beat = age % work_ms;
    const press = @min(beat, work_ms - beat);
    field[center][width - 2] = .{ .glyph = if (press >= 650) '│' else '╵', .faint = true };
    field[center][width - 1] = .{ .glyph = if (press >= 750) '╷' else '│' };
    return field;
}

fn settled(phase: Phase) Field {
    var field = blank;
    field[center][width - 1] = .{ .glyph = if (phase == .done) '✓' else '!' };
    return field;
}

fn ending(phase: Phase, now: u64, age: u64, worked: u64) Field {
    if (age >= ending_ms) return settled(phase);
    if (age < 180) return running(now, worked +| age * 4);
    var field = blank;
    if (phase == .done and age < 700) {
        field[center][width - 2] = .{ .glyph = if (age < 340) '╵' else '╲', .faint = true };
    }
    field[center][width - 1] = .{ .glyph = switch (phase) {
        .done => if (age < 340) '╯' else if (age < 700) '╱' else '✓',
        .failed => if (age < 420) '│' else if (age < 630) '╎' else if (age < 820) '⡃' else '!',
        else => unreachable,
    } };
    return field;
}

test "each tool ending has a distinct path from its running stroke" {
    const running_pose = Visual.sample(.running, 0, gather_ms, 0, false);
    const work_press = Visual.sample(.running, 0, gather_ms + work_ms / 2, 0, false);
    try std.testing.expect(!std.meta.eql(running_pose.field, work_press.field));
    for ([_]Phase{ .done, .failed }) |phase| {
        const first = Visual.sample(phase, 0, 0, gather_ms, false);
        const middle = Visual.sample(phase, 0, 500, gather_ms, false);
        const last = Visual.sample(phase, 0, ending_ms, gather_ms, false);
        try std.testing.expectEqual(running_pose.field, first.field);
        try std.testing.expect(!std.meta.eql(first.field, middle.field));
        try std.testing.expect(!std.meta.eql(middle.field, last.field));
        try std.testing.expectEqual(last.field, Visual.sample(phase, 0, 0, 0, true).field);
    }
}

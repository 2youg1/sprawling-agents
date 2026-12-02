// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");
const write = @import("leaf").write;

pub const History = struct {
    pub const capacity = 512;

    const Slot = struct {
        arena: std.heap.ArenaAllocator,
        entry: write.Entry,
    };

    allocator: std.mem.Allocator,
    slots: [capacity]Slot = undefined,
    first: usize = 0,
    count: usize = 0,

    pub fn append(self: *History, entry: write.Entry) !void {
        var arena = std.heap.ArenaAllocator.init(self.allocator);
        errdefer arena.deinit();
        const owned = try dupEntry(arena.allocator(), entry);
        const index = (self.first + self.count) % capacity;
        if (self.count == capacity) {
            self.slots[index].arena.deinit();
            self.first = (self.first + 1) % capacity;
        } else {
            self.count += 1;
        }
        self.slots[index] = .{ .arena = arena, .entry = owned };
    }

    pub fn ordered(self: *const History, output: *[capacity]write.Entry) []const write.Entry {
        for (output[0..self.count], 0..) |*dest, offset| {
            dest.* = self.slots[(self.first + offset) % capacity].entry;
        }
        return output[0..self.count];
    }

    pub fn clear(self: *History) void {
        for (0..self.count) |offset| self.slots[(self.first + offset) % capacity].arena.deinit();
        self.first = 0;
        self.count = 0;
    }
};

fn dupEntry(arena: std.mem.Allocator, entry: write.Entry) !write.Entry {
    return switch (entry) {
        .note => |s| .{ .note = try arena.dupe(u8, s) },
        .reply => |s| .{ .reply = try arena.dupe(u8, s) },
        .banner => |b| .{ .banner = .{
            .city = try arena.dupe(u8, b.city),
            .address = try arena.dupe(u8, b.address),
            .url = try arena.dupe(u8, b.url),
        } },
        .you => |y| .{ .you = .{ .at = y.at, .said = try arena.dupe(u8, y.said) } },
        .head => |h| blk: {
            const facts = try arena.alloc([]const u8, h.facts.len);
            for (h.facts, 0..) |f, i| facts[i] = try arena.dupe(u8, f);
            break :blk .{ .head = .{ .at = h.at, .resident = try arena.dupe(u8, h.resident), .facts = facts } };
        },
        .reasoning => |n| .{ .reasoning = n },
        .tool => |t| .{ .tool = .{
            .at = t.at,
            .name = try arena.dupe(u8, t.name),
            .subject = try arena.dupe(u8, t.subject),
            .took_us = t.took_us,
            .outcome = t.outcome,
        } },
        .ended => |e| .{ .ended = e },
        .resolved => |r| .{ .resolved = .{ .at = r.at, .verdict = r.verdict, .what = try arena.dupe(u8, r.what) } },
    };
}

test "evicted quiet replies release their bytes and the retained window replays in order" {
    var debug: std.heap.DebugAllocator(.{ .enable_memory_limit = true }) = .init;
    defer std.testing.expect(debug.deinit() == .ok) catch @panic("quiet history leak");
    var history = History{ .allocator = debug.allocator() };
    defer history.clear();
    var payload: [1024]u8 = @splat('z');
    for (0..History.capacity) |_| try history.append(.{ .reply = &payload });
    const warm = debug.total_requested_bytes;
    for (0..(3 * History.capacity + 17)) |i| {
        std.mem.writeInt(u32, payload[0..4], @intCast(i), .little);
        try history.append(.{ .reply = &payload });
    }
    try std.testing.expectEqual(warm, debug.total_requested_bytes);
    var out: [History.capacity]write.Entry = undefined;
    const held = history.ordered(&out);
    try std.testing.expectEqual(History.capacity, held.len);
    for (held, 0..) |entry, i| {
        try std.testing.expectEqual(2 * History.capacity + 17 + i, std.mem.readInt(u32, entry.reply[0..4], .little));
    }
    history.clear();
    try std.testing.expectEqual(0, debug.total_requested_bytes);
}

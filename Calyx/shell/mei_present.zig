// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");
const leaf = @import("leaf");
const write = leaf.write;

pub const MAX_HZ: u64 = 360;
pub const MIN_INTERVAL_NS: u64 = 1_000_000_000 / MAX_HZ;
const tide = leaf.activity;
const motion_interval_ms = 40;
const Subject = enum { tool, task };

pub const Activity = struct {
    phase: ?tide.Phase = null,
    began_ms: u64 = 0,
    worked_ms: u64 = 0,
    wave_ms: u64 = 0,
    subject: Subject = .tool,

    pub fn sync(self: *Activity, next: ?tide.Phase, now: u64) bool {
        if (self.phase == next) return false;
        if (next != .running and self.isHolding(now)) return false;
        self.wave_ms = if (self.phase == .thinking and next == .running) now -| self.began_ms else 0;
        self.phase = next;
        self.began_ms = now;
        return true;
    }

    pub fn observe(self: *Activity, entries: []const write.Entry, now: u64) void {
        var tool_failed: ?bool = null;
        for (entries) |entry| switch (entry) {
            .tool => |tool| {
                if (self.phase == .running) tool_failed = (tool_failed orelse false) or tool.outcome == .Failed;
            },
            .ended => |ended| {
                switch (ended.ending) {
                    .Done => {
                        if (!self.isHolding(now)) self.finish(.task, false, now);
                    },
                    .Failed => self.finish(.task, true, now),
                    .Cancelled => self.* = .{},
                    .Limit => {},
                }
                return;
            },
            else => {},
        };
        if (tool_failed) |failed| self.finish(.tool, failed, now);
    }

    fn finish(self: *Activity, subject: Subject, failed: bool, now: u64) void {
        const age = now -| self.began_ms;
        if (self.phase == .thinking) self.wave_ms = age;
        self.worked_ms = if (self.phase == .running) age else if (self.isEnding()) self.worked_ms else 0;
        self.subject = subject;
        self.phase = if (failed) .failed else .done;
        self.began_ms = now;
    }

    pub fn status(self: Activity) ?write.Activity {
        return switch (self.phase orelse return null) {
            .thinking => .thinking,
            .running => .{ .calling = "python" },
            .done, .failed => .{ .calling = if (self.subject == .task) "Mei" else "python" },
        };
    }

    pub fn visual(self: Activity, now: u64, still: bool) ?tide.Visual {
        const phase = self.phase orelse return null;
        const age = now -| self.began_ms;
        return .sample(phase, self.wave_ms +| age, age, self.worked_ms, still);
    }

    pub fn wakeMs(self: Activity, now: u64, animated: bool) ?i32 {
        if (self.isEnding()) {
            const age = now -| self.began_ms;
            if (animated and age < tide.ending_ms) return motion_interval_ms;
            return @intCast((tide.ending_ms + tide.hold_ms) -| age);
        }
        return if (self.phase != null and animated) motion_interval_ms else null;
    }

    fn isHolding(self: Activity, now: u64) bool {
        return self.isEnding() and now -| self.began_ms < tide.ending_ms + tide.hold_ms;
    }

    fn isEnding(self: Activity) bool {
        return self.phase == .done or self.phase == .failed;
    }
};

test "a result survives an immediate reply, yields to another tool, and expires on time" {
    var active: Activity = .{};
    try std.testing.expect(active.sync(.running, 10));
    active.finish(.tool, true, 1000);
    try std.testing.expect(!active.sync(null, 1000 + tide.ending_ms));
    try std.testing.expectEqual(@as(?i32, tide.hold_ms), active.wakeMs(1000 + tide.ending_ms, true));
    try std.testing.expect(active.sync(.running, 2000));
    active.finish(.tool, false, 3000);
    try std.testing.expect(active.sync(.thinking, 3000 + tide.ending_ms + tide.hold_ms));
    try std.testing.expectEqual(@as(?tide.Phase, .thinking), active.phase);
    try std.testing.expectEqual(@as(?i32, null), active.wakeMs(5000, false));
}

test "task failure overrides a tool result and completes the thinking phase" {
    const failed: write.Entry = .{ .ended = .{ .at = null, .ending = .Failed, .took_s = null } };
    for ([_]tide.Phase{ .thinking, .running }) |phase| {
        var active: Activity = .{};
        try std.testing.expect(active.sync(phase, 10));
        if (phase == .running) {
            active.observe(&.{.{ .tool = .{
                .at = null,
                .name = "python",
                .subject = "",
                .took_us = null,
                .outcome = .Answered,
            } }}, 450);
            try std.testing.expectEqualStrings("python", active.status().?.calling);
            try std.testing.expectEqual(@as(?tide.Phase, .done), active.phase);
        }
        active.observe(&.{failed}, 500);
        try std.testing.expectEqualStrings("Mei", active.status().?.calling);
        try std.testing.expectEqual(@as(?tide.Phase, .failed), active.phase);
        try std.testing.expect(!active.sync(null, 700));
    }
}

test "a turn without tools settles and a recovered turn retains its tool ending" {
    const done: write.Entry = .{ .ended = .{ .at = null, .ending = .Done, .took_s = null } };
    var active: Activity = .{};
    try std.testing.expect(active.sync(.thinking, 10));
    active.observe(&.{done}, 100);
    try std.testing.expectEqualStrings("Mei", active.status().?.calling);
    try std.testing.expectEqual(@as(?tide.Phase, .done), active.phase);

    try std.testing.expect(active.sync(.running, 200));
    active.finish(.tool, true, 300);
    active.observe(&.{done}, 400);
    try std.testing.expectEqualStrings("python", active.status().?.calling);
    try std.testing.expectEqual(@as(?tide.Phase, .failed), active.phase);

    active.observe(&.{done}, 300 + tide.ending_ms + tide.hold_ms);
    try std.testing.expectEqualStrings("Mei", active.status().?.calling);
    try std.testing.expectEqual(@as(?tide.Phase, .done), active.phase);

    active.observe(&.{.{ .ended = .{ .at = null, .ending = .Cancelled, .took_s = null } }}, 2000);
    try std.testing.expect(active.status() == null);
}

pub const Cadence = struct {
    dirty: bool = false,
    last_ns: ?u64 = null,

    pub fn mark(self: *Cadence) void {
        self.dirty = true;
    }

    pub fn due(self: *const Cadence, now_ns: u64, force: bool) bool {
        if (!self.dirty) return false;
        if (force) return true;
        const last = self.last_ns orelse return true;
        return now_ns -| last >= MIN_INTERVAL_NS;
    }

    pub fn waitMs(self: *const Cadence, now_ns: u64) i32 {
        if (!self.dirty) return -1;
        const last = self.last_ns orelse return 0;
        const elapsed = now_ns -| last;
        if (elapsed >= MIN_INTERVAL_NS) return 0;
        const left_ns = MIN_INTERVAL_NS - elapsed;
        const ms = (left_ns + 999_999) / 1_000_000;
        return @intCast(@min(ms, std.math.maxInt(i32)));
    }

    pub fn presented(self: *Cadence, now_ns: u64) void {
        self.dirty = false;
        self.last_ns = now_ns;
    }
};

pub fn cloneEntry(allocator: std.mem.Allocator, entry: write.Entry) !write.Entry {
    return switch (entry) {
        .banner => |b| .{ .banner = .{
            .city = try allocator.dupe(u8, b.city),
            .address = try allocator.dupe(u8, b.address),
            .url = try allocator.dupe(u8, b.url),
        } },
        .you => |y| .{ .you = .{
            .at = y.at,
            .said = try allocator.dupe(u8, y.said),
        } },
        .head => |h| .{ .head = .{
            .at = h.at,
            .resident = try allocator.dupe(u8, h.resident),
            .facts = try cloneFacts(allocator, h.facts),
        } },
        .reasoning => |thought| .{ .reasoning = .{
            .characters = thought.characters,
            .body = try allocator.dupe(u8, thought.body),
        } },
        .tool => |t| .{ .tool = .{
            .at = t.at,
            .name = try allocator.dupe(u8, t.name),
            .subject = try allocator.dupe(u8, t.subject),
            .took_us = t.took_us,
            .outcome = t.outcome,
        } },
        .reply => |s| .{ .reply = try allocator.dupe(u8, s) },
        .note => |s| .{ .note = try allocator.dupe(u8, s) },
        .ended => |e| .{ .ended = e },
        .resolved => |r| .{ .resolved = .{
            .at = r.at,
            .verdict = r.verdict,
            .what = try allocator.dupe(u8, r.what),
        } },
    };
}

fn cloneFacts(allocator: std.mem.Allocator, facts: []const []const u8) ![]const []const u8 {
    if (facts.len == 0) return &.{};
    const out = try allocator.alloc([]const u8, facts.len);
    for (facts, 0..) |fact, i| {
        out[i] = try allocator.dupe(u8, fact);
    }
    return out;
}

test "a dirty cadence is due immediately then waits the 360 Hz interval" {
    var cadence: Cadence = .{};
    try std.testing.expect(!cadence.due(0, false));
    cadence.mark();
    try std.testing.expect(cadence.due(0, false));
    cadence.presented(1_000);
    cadence.mark();
    try std.testing.expect(!cadence.due(1_000 + MIN_INTERVAL_NS - 1, false));
    try std.testing.expect(cadence.due(1_000 + MIN_INTERVAL_NS - 1, true));
    try std.testing.expect(cadence.due(1_000 + MIN_INTERVAL_NS, false));
    try std.testing.expectEqual(@as(i32, 0), cadence.waitMs(1_000 + MIN_INTERVAL_NS));
    cadence.presented(1_000 + MIN_INTERVAL_NS);
    cadence.mark();
    try std.testing.expectEqual(@as(i32, 1), cadence.waitMs(1_000 + MIN_INTERVAL_NS + MIN_INTERVAL_NS - 1));
}

test "force presents even when the interval has not elapsed" {
    var cadence: Cadence = .{};
    cadence.mark();
    cadence.presented(10);
    cadence.mark();
    try std.testing.expect(cadence.due(10, true));
    try std.testing.expect(!cadence.due(10, false));
}

test "cloned head facts survive freeing the source model bytes" {
    const gpa = std.testing.allocator;
    const model = try gpa.dupe(u8, "provider/old");
    const facts = try gpa.alloc([]const u8, 1);
    facts[0] = model;
    const entry: write.Entry = .{ .head = .{
        .at = 12,
        .resident = "Mei",
        .facts = facts,
    } };

    var queue_arena = std.heap.ArenaAllocator.init(gpa);
    defer queue_arena.deinit();
    const cloned = try cloneEntry(queue_arena.allocator(), entry);

    gpa.free(model);
    gpa.free(facts);

    try std.testing.expectEqual(@as(?u32, 12), cloned.head.at);
    try std.testing.expectEqualStrings("Mei", cloned.head.resident);
    try std.testing.expectEqual(@as(usize, 1), cloned.head.facts.len);
    try std.testing.expectEqualStrings("provider/old", cloned.head.facts[0]);
}

test "cloned you text survives freeing the temporary said buffer" {
    const gpa = std.testing.allocator;
    const said = try gpa.dupe(u8, "resume after you");
    const entry: write.Entry = .{ .you = .{ .at = 1, .said = said } };

    var queue_arena = std.heap.ArenaAllocator.init(gpa);
    defer queue_arena.deinit();
    const cloned = try cloneEntry(queue_arena.allocator(), entry);
    gpa.free(said);

    try std.testing.expectEqualStrings("resume after you", cloned.you.said);
}

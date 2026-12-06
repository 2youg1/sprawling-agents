// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");
const leaf = @import("leaf");
const write = leaf.write;
const part = leaf.part;
const local_time = @import("local_time.zig");
const program_status = @import("program_status.zig");
const mei_process = @import("mei_process.zig");

pub const PythonBody = struct {
    code: []u8,
    output: []u8,
    took_us: ?u64,
    outcome: part.Outcome,
    at: ?u32,
};

const Pending = struct { id: []u8, code: []u8 };

const empty_code: [0]u8 = .{};

pub const Seen = struct {
    gpa: std.mem.Allocator,
    model: []u8,
    effort: []u8,
    effort_actual: bool = false,
    efforts: std.ArrayList([]u8) = .empty,
    response_input: ?u64 = null,
    session_input: u64 = 0,
    missing_usage: u64 = 0,
    usage_rows: std.ArrayList([]u8) = .empty,
    cache_input: u64 = 0,
    cache_read: u64 = 0,
    comparable_usage: usize = 0,
    agents_loaded: bool = false,
    step: u64 = 0,
    since: ?u64 = null,
    calling: bool = false,
    rest: program_status.Rest = .idle,
    headed: bool = false,
    last_text: []u8 = "",
    draft: []u8 = "",
    echo: []u8 = "",
    wave_ms: ?u64 = null,
    pending: std.ArrayList(Pending) = .empty,
    bodies: std.ArrayList(PythonBody) = .empty,
    run: bool = false,

    pub fn init(gpa: std.mem.Allocator, model: []const u8) !Seen {
        return .{
            .gpa = gpa,
            .model = try gpa.dupe(u8, model),
            .effort = try gpa.dupe(u8, "high"),
            .last_text = try gpa.dupe(u8, ""),
            .draft = try gpa.dupe(u8, ""),
            .echo = try gpa.dupe(u8, ""),
        };
    }

    pub fn deinit(self: *Seen) void {
        self.gpa.free(self.model);
        self.gpa.free(self.effort);
        self.clearEfforts();
        self.efforts.deinit(self.gpa);
        self.gpa.free(self.last_text);
        self.gpa.free(self.draft);
        self.gpa.free(self.echo);
        self.clearPending();
        self.pending.deinit(self.gpa);
        self.clearBodies();
        self.bodies.deinit(self.gpa);
        self.clearUsage();
        self.usage_rows.deinit(self.gpa);
        self.* = undefined;
    }

    pub fn suppressEcho(self: *Seen, text: []const u8) void {
        self.replace(&self.echo, text);
    }

    pub fn takeBodies(self: *Seen) ![]PythonBody {
        if (self.bodies.items.len == 0) return &.{};
        return try self.bodies.toOwnedSlice(self.gpa);
    }

    pub fn draftText(self: *const Seen) []const u8 {
        return self.draft;
    }

    fn replace(self: *Seen, field: *[]u8, value: []const u8) void {
        const owned = self.gpa.dupe(u8, value) catch return;
        self.gpa.free(field.*);
        field.* = owned;
    }

    fn clearEfforts(self: *Seen) void {
        for (self.efforts.items) |level| self.gpa.free(level);
        self.efforts.clearRetainingCapacity();
    }

    pub fn reset(self: *Seen) void {
        self.since = null;
        self.calling = false;
        self.rest = .idle;
        self.headed = false;
        self.response_input = null;
        self.session_input = 0;
        self.missing_usage = 0;
        self.clearUsage();
        self.cache_input = 0;
        self.cache_read = 0;
        self.comparable_usage = 0;
        self.agents_loaded = false;
        self.step = 0;
        self.run = false;
        self.effort_actual = false;
        self.setLast("");
        self.clearDraft();
        self.clearPending();
        self.clearBodies();
        self.wave_ms = null;
        self.replace(&self.echo, "");
    }

    pub fn begin(self: *Seen, at: u64) void {
        self.run = true;
        self.since = at;
        self.calling = false;
        self.rest = .idle;
        self.headed = false;
        self.response_input = null;
        self.effort_actual = false;
        self.setLast("");
        self.clearDraft();
        self.clearPending();
        self.wave_ms = null;
    }

    pub fn counts(self: *const Seen) program_status.Counts {
        return .{ .runs = if (self.run) 1 else 0, .approvals = 0 };
    }

    pub fn effortLevels(self: *const Seen) []const []const u8 {
        return self.efforts.items;
    }

    pub fn currentEffort(self: *const Seen) []const u8 {
        return self.effort;
    }

    pub fn requestEffort(self: *Seen, effort: []const u8) void {
        self.replace(&self.effort, effort);
        self.effort_actual = false;
    }

    pub fn offer(self: *Seen, buf: []u8) []const u8 {
        const request = if (self.effort_actual) "" else "req. ";
        var input_buf: [30]u8 = undefined;
        const input = if (self.missing_usage > 0 and self.missing_usage == self.step)
            "—"
        else
            std.fmt.bufPrint(&input_buf, "{s}{d}", .{ if (self.missing_usage == 0) "" else "≥", self.session_input }) catch unreachable;
        const summary = std.fmt.bufPrint(buf, "step {d} · in {s} · {s}{s}", .{
            self.step,
            input,
            request,
            self.effort,
        }) catch return self.model;
        const model = std.fmt.bufPrint(buf[summary.len..], " · {s}", .{self.model}) catch return summary;
        return buf[0 .. summary.len + model.len];
    }

    pub fn sessionUsage(self: *const Seen, buf: []u8) ![]const u8 {
        return std.fmt.bufPrint(buf, "{{\"type\":\"mei.obs\",\"kind\":\"session_usage\",\"steps\":{d},\"input\":{d},\"missing\":{d}}}", .{
            self.step,
            self.session_input,
            self.missing_usage,
        });
    }

    fn clearUsage(self: *Seen) void {
        for (self.usage_rows.items) |row| self.gpa.free(row);
        self.usage_rows.clearRetainingCapacity();
    }

    pub fn usageReport(self: *const Seen, arena: std.mem.Allocator) ![]write.Entry {
        if (self.usage_rows.items.len == 0) return noteEntries(arena, "No provider usage reports in this session");
        var entries: std.ArrayList(write.Entry) = .empty;
        const title = if (self.comparable_usage == 0)
            "Provider usage · cache totals unavailable"
        else
            try std.fmt.allocPrint(arena, "Provider usage · {d}/{d} input tokens read from cache across {d}/{d} reports", .{
                self.cache_read,
                self.cache_input,
                self.comparable_usage,
                self.usage_rows.items.len,
            });
        try entries.append(arena, .{ .note = title });
        for (self.usage_rows.items) |row| try entries.append(arena, .{ .note = row });
        return entries.items;
    }

    pub fn line(self: *Seen, arena: std.mem.Allocator, raw: []const u8, at: u64) ![]write.Entry {
        var parsed = std.json.parseFromSlice(std.json.Value, arena, raw, .{}) catch {
            return try noteEntries(arena, raw);
        };
        defer parsed.deinit();
        return self.projectLine(arena, raw, parsed.value, at);
    }

    pub fn projectLine(self: *Seen, arena: std.mem.Allocator, raw: []const u8, value: std.json.Value, at: u64) ![]write.Entry {
        if (value != .object) return try noteEntries(arena, raw);
        if (value.object.get("type")) |ty| {
            if (ty == .string and std.mem.eql(u8, ty.string, "mei.obs")) {
                return try self.observation(arena, raw, value);
            }
            if (ty == .string and std.mem.eql(u8, ty.string, "mei.stream")) {
                return try self.stream(arena, value, at);
            }
        }
        const role = value.object.get("role") orelse return try noteEntries(arena, raw);
        const content = value.object.get("content") orelse return try noteEntries(arena, raw);
        if (role != .string) return try noteEntries(arena, raw);
        if (std.mem.eql(u8, role.string, "assistant")) {
            self.countResponse();
            self.clearDraft();
            return try self.assistant(arena, content, at);
        }
        if (std.mem.eql(u8, role.string, "user")) return try self.userMessage(arena, content, at);
        return try noteEntries(arena, raw);
    }

    fn countResponse(self: *Seen) void {
        self.step +|= 1;
        if (self.response_input) |tokens| self.session_input +|= tokens else self.missing_usage +|= 1;
        self.response_input = null;
    }

    fn stream(self: *Seen, arena: std.mem.Allocator, value: std.json.Value, at: u64) ![]write.Entry {
        const kind = if (value.object.get("kind")) |k| (if (k == .string) k.string else "") else "";
        if (std.mem.eql(u8, kind, "delta")) {
            const text = if (value.object.get("text")) |tx| (if (tx == .string) tx.string else "") else "";
            if (text.len > 0) self.appendDraft(text);
            return &.{};
        }
        if (std.mem.eql(u8, kind, "commit")) {
            return try self.commitDraft(arena, at);
        }
        return &.{};
    }

    pub fn flushDraft(self: *Seen, arena: std.mem.Allocator, at: u64) ![]write.Entry {
        return try self.commitDraft(arena, at);
    }

    fn commitDraft(self: *Seen, arena: std.mem.Allocator, at: u64) ![]write.Entry {
        if (self.draft.len == 0) return &.{};
        var entries: std.ArrayList(write.Entry) = .empty;
        if (!self.headed) try entries.append(arena, try self.headEntry(arena, at));
        const said = try arena.dupe(u8, self.draft);
        self.setLast(said);
        self.clearDraft();
        try entries.append(arena, .{ .reply = said });
        return try entries.toOwnedSlice(arena);
    }

    fn headEntry(self: *Seen, arena: std.mem.Allocator, at: u64) !write.Entry {
        self.headed = true;
        const facts: []const []const u8 = if (self.model.len == 0) &.{} else blk: {
            const owned = try arena.dupe(u8, self.model);
            const list = try arena.alloc([]const u8, 1);
            list[0] = owned;
            break :blk list;
        };
        return .{ .head = .{
            .at = tod(at),
            .resident = "Mei",
            .facts = facts,
        } };
    }

    fn appendDraft(self: *Seen, text: []const u8) void {
        const next = std.fmt.allocPrint(self.gpa, "{s}{s}", .{ self.draft, text }) catch return;
        self.gpa.free(self.draft);
        self.draft = next;
    }

    fn clearDraft(self: *Seen) void {
        if (self.draft.len == 0) return;
        const empty = self.gpa.alloc(u8, 0) catch return;
        self.gpa.free(self.draft);
        self.draft = empty;
    }

    fn observation(self: *Seen, arena: std.mem.Allocator, raw: []const u8, value: std.json.Value) ![]write.Entry {
        const kind = if (value.object.get("kind")) |k| (if (k == .string) k.string else "") else "";
        if (std.mem.eql(u8, kind, "model")) {
            if (value.object.get("model")) |model| {
                if (model == .string) self.replace(&self.model, model.string);
            }
            if (value.object.get("effort")) |effort| {
                if (effort == .string) self.requestEffort(effort.string);
            }
            if (value.object.get("efforts")) |levels| {
                if (levels == .array) {
                    self.clearEfforts();
                    for (levels.array.items) |level| {
                        if (level != .string) continue;
                        const owned = self.gpa.dupe(u8, level.string) catch continue;
                        self.efforts.append(self.gpa, owned) catch {
                            self.gpa.free(owned);
                            continue;
                        };
                    }
                }
            }
        } else if (std.mem.eql(u8, kind, "route")) {
            const available = if (value.object.get("available")) |flag| flag == .bool and flag.bool else false;
            if (available) {
                if (value.object.get("model")) |model| {
                    if (model == .string) self.replace(&self.model, model.string);
                }
                if (value.object.get("effort")) |effort| {
                    if (effort == .string) {
                        self.replace(&self.effort, effort.string);
                        self.effort_actual = true;
                    }
                }
            } else {
                self.effort_actual = false;
            }
        } else if (std.mem.eql(u8, kind, "usage")) {
            if (value.object.get("usage")) |usage| {
                const row = try self.gpa.dupe(u8, raw);
                errdefer self.gpa.free(row);
                try self.usage_rows.append(self.gpa, row);
                if (usage == .object) {
                    var used: ?u64 = null;
                    for ([_][]const u8{ "input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens" }) |name| {
                        if (usage.object.get(name)) |tokens| {
                            if (number(tokens)) |n| used = (used orelse 0) +| n;
                        }
                    }
                    self.response_input = used orelse if (usage.object.get("prompt_tokens")) |item| number(item) else null;
                    if (cacheUsage(usage.object)) |reported| {
                        self.cache_input +|= reported.input;
                        self.cache_read +|= reported.read;
                        self.comparable_usage +|= 1;
                    }
                }
            }
        } else if (std.mem.eql(u8, kind, "tool_wave_unpairable")) {
            self.countResponse();
        } else if (std.mem.eql(u8, kind, "session_usage")) {
            const steps = number(value.object.get("steps") orelse return &.{}) orelse return &.{};
            const input = number(value.object.get("input") orelse return &.{}) orelse return &.{};
            const missing = number(value.object.get("missing") orelse return &.{}) orelse return &.{};
            if (missing > steps) return &.{};
            self.step = steps;
            self.session_input = input;
            self.missing_usage = missing;
        } else if (std.mem.eql(u8, kind, "workspace")) {
            if (value.object.get("agents")) |agents| {
                if (agents == .bool) self.agents_loaded = agents.bool;
            }
        } else if (std.mem.eql(u8, kind, "tool_start")) {
            self.calling = true;
        } else if (std.mem.eql(u8, kind, "image")) {
            const preview = value.object.get("preview") orelse return &.{};
            if (preview == .string) return noteEntries(arena, try arena.dupe(u8, preview.string));
        }
        return &.{};
    }

    fn assistant(self: *Seen, arena: std.mem.Allocator, content: std.json.Value, at: u64) ![]write.Entry {
        var entries: std.ArrayList(write.Entry) = .empty;
        if (!self.headed) try entries.append(arena, try self.headEntry(arena, at));
        if (content == .string) {
            const text = try arena.dupe(u8, content.string);
            self.setLast(text);
            if (text.len > 0) try entries.append(arena, .{ .reply = text });
            return try entries.toOwnedSlice(arena);
        }
        if (content != .array) return try entries.toOwnedSlice(arena);
        var text: std.ArrayList(u8) = .empty;
        defer text.deinit(arena);
        var reply_start: usize = 0;
        for (content.array.items) |block| {
            if (block != .object) continue;
            const ty = if (block.object.get("type")) |t| (if (t == .string) t.string else "") else "";
            if (std.mem.eql(u8, ty, "thinking")) {
                if (block.object.get("thinking")) |th| {
                    if (th == .string and th.string.len != 0) {
                        if (reply_start < text.items.len) {
                            try entries.append(arena, .{ .reply = try arena.dupe(u8, text.items[reply_start..]) });
                            reply_start = text.items.len;
                        }
                        const body = try arena.dupe(u8, th.string);
                        try entries.append(arena, .{ .reasoning = .{
                            .characters = std.unicode.utf8CountCodepoints(body) catch body.len,
                            .body = body,
                        } });
                    }
                }
            } else if (std.mem.eql(u8, ty, "text")) {
                if (block.object.get("text")) |tx| {
                    if (tx == .string) try text.appendSlice(arena, tx.string);
                }
            } else if (std.mem.eql(u8, ty, "tool_use")) {
                self.noteCall(block, at);
            }
        }
        const said = try text.toOwnedSlice(arena);
        if (reply_start < said.len) try entries.append(arena, .{ .reply = said[reply_start..] });
        self.setLast(said);
        return try entries.toOwnedSlice(arena);
    }

    fn userMessage(self: *Seen, arena: std.mem.Allocator, content: std.json.Value, at: u64) ![]write.Entry {
        const mark = self.bodies.items.len;
        errdefer self.rollbackBodies(mark);
        if (content == .string) return try self.youUnlessEcho(arena, content.string, at);
        var entries: std.ArrayList(write.Entry) = .empty;
        if (content != .array) return try entries.toOwnedSlice(arena);
        var said: std.ArrayList(u8) = .empty;
        defer said.deinit(arena);
        for (content.array.items, 0..) |block, index| {
            if (block != .object) continue;
            const ty = if (block.object.get("type")) |t| (if (t == .string) t.string else "") else "";
            if (std.mem.eql(u8, ty, "tool_result")) {
                try self.oneResult(&entries, arena, block, at);
            } else if (std.mem.eql(u8, ty, "text")) {
                if (block.object.get("text")) |text| {
                    if (text == .string and text.string.len > 0) {
                        if (!self.headed and index == 0 and isWorkspaceGuide(text.string)) {
                            self.agents_loaded = true;
                            continue;
                        }
                        if (said.items.len > 0) try said.append(arena, '\n');
                        try said.appendSlice(arena, text.string);
                    }
                }
            }
        }
        if (said.items.len > 0) {
            if (!(self.echo.len > 0 and std.mem.eql(u8, self.echo, said.items))) {
                try entries.append(arena, .{ .you = .{ .at = tod(at), .said = try arena.dupe(u8, said.items) } });
            } else self.replace(&self.echo, "");
        }
        self.calling = false;
        self.wave_ms = null;
        return try entries.toOwnedSlice(arena);
    }

    fn youUnlessEcho(self: *Seen, arena: std.mem.Allocator, said: []const u8, at: u64) ![]write.Entry {
        if (said.len == 0) return &.{};
        if (self.echo.len > 0 and std.mem.eql(u8, self.echo, said)) {
            self.replace(&self.echo, "");
            return &.{};
        }
        const entries = try arena.alloc(write.Entry, 1);
        entries[0] = .{ .you = .{ .at = tod(at), .said = try arena.dupe(u8, said) } };
        return entries;
    }

    fn noteCall(self: *Seen, block: std.json.Value, at: u64) void {
        if (self.wave_ms == null) self.wave_ms = at;
        const id = if (block.object.get("id")) |value| (if (value == .string) value.string else "") else "";
        const code = if (block.object.get("input")) |input|
            (if (input == .object) (if (input.object.get("code")) |value| (if (value == .string) value.string else "") else "") else "")
        else
            "";
        const owned_id = self.gpa.dupe(u8, id) catch return;
        const owned_code = self.gpa.dupe(u8, code) catch {
            self.gpa.free(owned_id);
            return;
        };
        self.pending.append(self.gpa, .{ .id = owned_id, .code = owned_code }) catch {
            self.gpa.free(owned_id);
            self.gpa.free(owned_code);
        };
    }

    fn oneResult(self: *Seen, entries: *std.ArrayList(write.Entry), arena: std.mem.Allocator, block: std.json.Value, at: u64) !void {
        const id = if (block.object.get("tool_use_id")) |value| (if (value == .string) value.string else "") else "";
        const failed = if (block.object.get("is_error")) |value| value == .bool and value.bool else false;
        const code = self.takeCode(id);
        const output = if (block.object.get("content")) |result| try self.ownResult(result) else try self.gpa.dupe(u8, "");
        const took_us = if (self.wave_ms) |start| if (at > start) (at - start) * 1000 else null else null;
        self.bodies.append(self.gpa, .{
            .code = code,
            .output = output,
            .took_us = took_us,
            .outcome = if (failed) .Failed else .Answered,
            .at = tod(at),
        }) catch {
            self.release(code);
            self.release(output);
            return error.OutOfMemory;
        };
        errdefer {
            const dropped = self.bodies.pop().?;
            self.release(dropped.code);
            self.release(dropped.output);
        }
        try entries.append(arena, .{ .tool = .{
            .at = tod(at),
            .name = "python",
            .subject = "",
            .took_us = took_us,
            .outcome = if (failed) .Failed else .Answered,
        } });
    }

    fn takeCode(self: *Seen, id: []const u8) []u8 {
        if (id.len == 0) {
            if (self.pending.items.len == 0) return self.gpa.dupe(u8, "") catch @constCast(&empty_code);
            const item = self.pending.orderedRemove(0);
            self.gpa.free(item.id);
            return item.code;
        }
        var index: usize = 0;
        while (index < self.pending.items.len) : (index += 1) {
            if (std.mem.eql(u8, self.pending.items[index].id, id)) {
                const item = self.pending.orderedRemove(index);
                self.gpa.free(item.id);
                return item.code;
            }
        }
        return self.gpa.dupe(u8, "") catch @constCast(&empty_code);
    }

    fn rollbackBodies(self: *Seen, mark: usize) void {
        while (self.bodies.items.len > mark) {
            const dropped = self.bodies.pop().?;
            self.release(dropped.code);
            self.release(dropped.output);
        }
    }

    fn ownResult(self: *Seen, result: std.json.Value) ![]u8 {
        switch (result) {
            .string => |text| return try self.gpa.dupe(u8, text),
            .array => |parts| {
                var out: std.ArrayList(u8) = .empty;
                errdefer out.deinit(self.gpa);
                for (parts.items) |item| {
                    if (item != .object) continue;
                    const kind = if (item.object.get("type")) |t| (if (t == .string) t.string else "") else "";
                    const piece: []const u8 = if (std.mem.eql(u8, kind, "text")) blk: {
                        if (item.object.get("text")) |text| {
                            if (text == .string) break :blk text.string;
                        }
                        break :blk "";
                    } else if (std.mem.eql(u8, kind, "image"))
                        "[image attached]"
                    else
                        "";
                    if (piece.len == 0) continue;
                    if (out.items.len > 0) try out.append(self.gpa, '\n');
                    try out.appendSlice(self.gpa, piece);
                }
                return try out.toOwnedSlice(self.gpa);
            },
            else => return try std.json.Stringify.valueAlloc(self.gpa, result, .{}),
        }
    }

    fn clearPending(self: *Seen) void {
        for (self.pending.items) |item| {
            self.gpa.free(item.id);
            self.gpa.free(item.code);
        }
        self.pending.clearRetainingCapacity();
    }

    fn clearBodies(self: *Seen) void {
        for (self.bodies.items) |body| {
            self.release(body.code);
            self.release(body.output);
        }
        self.bodies.clearRetainingCapacity();
    }

    fn release(self: *Seen, text: []u8) void {
        if (text.ptr == &empty_code) return;
        self.gpa.free(text);
    }

    pub fn finished(self: *Seen, arena: std.mem.Allocator, result: mei_process.Result, at: u64) ![]write.Entry {
        const ending: part.Ending = switch (result) {
            .ok => blk: {
                self.rest = .done;
                break :blk .Done;
            },
            .err => blk: {
                self.rest = .failed;
                break :blk .Failed;
            },
        };
        const answer: ?[]const u8 = switch (result) {
            .ok => |s| s,
            .err => |s| s,
        };
        const took_s = if (self.since) |since| if (at >= since) (at - since) / 1000 else null else null;
        self.run = false;
        self.since = null;
        self.calling = false;
        var entries: std.ArrayList(write.Entry) = .empty;
        const flushed = try self.commitDraft(arena, at);
        try entries.appendSlice(arena, flushed);
        if (answer) |a| {
            if (a.len > 0) {
                if (ending == .Done and !std.mem.eql(u8, a, self.last_text)) {
                    try entries.append(arena, .{ .reply = try arena.dupe(u8, a) });
                } else if (ending == .Failed) {
                    try entries.append(arena, .{ .note = try arena.dupe(u8, a) });
                }
            }
        }
        try entries.append(arena, .{ .ended = .{ .at = tod(at), .ending = ending, .took_s = took_s } });
        return try entries.toOwnedSlice(arena);
    }

    pub fn cancelled(self: *Seen, arena: std.mem.Allocator, at: u64) ![]write.Entry {
        self.rest = .idle;
        const took_s = if (self.since) |since| if (at >= since) (at - since) / 1000 else null else null;
        self.run = false;
        self.since = null;
        self.calling = false;
        var entries: std.ArrayList(write.Entry) = .empty;
        const flushed = try self.commitDraft(arena, at);
        try entries.appendSlice(arena, flushed);
        try entries.append(arena, .{ .ended = .{ .at = tod(at), .ending = .Cancelled, .took_s = took_s } });
        return try entries.toOwnedSlice(arena);
    }

    fn setLast(self: *Seen, text: []const u8) void {
        self.replace(&self.last_text, text);
    }
};

const CacheUsage = struct { input: u64, read: u64 };

fn cacheUsage(usage: std.json.ObjectMap) ?CacheUsage {
    if (usage.get("magpie_cache_unknown")) |unknown| {
        if (unknown == .bool and unknown.bool) return null;
    }
    if (usage.get("magpie_estimated")) |estimated| {
        if (estimated != .null) return null;
    }
    if (usage.get("cache_read_input_tokens")) |read_tokens| {
        const read = number(read_tokens) orelse return null;
        const input = number(usage.get("input_tokens") orelse return null) orelse return null;
        const written = number(usage.get("cache_creation_input_tokens") orelse return null) orelse return null;
        return .{ .input = input +| written +| read, .read = read };
    }
    for ([_][]const u8{ "input", "prompt" }) |name| {
        const input_key = if (std.mem.eql(u8, name, "input")) "input_tokens" else "prompt_tokens";
        const details_key = if (std.mem.eql(u8, name, "input")) "input_tokens_details" else "prompt_tokens_details";
        const details = usage.get(details_key) orelse continue;
        if (details != .object) continue;
        const input = number(usage.get(input_key) orelse continue) orelse continue;
        const read = number(details.object.get("cached_tokens") orelse continue) orelse continue;
        if (read <= input) return .{ .input = input, .read = read };
    }
    return null;
}

fn number(value: std.json.Value) ?u64 {
    return switch (value) {
        .integer => |integer| std.math.cast(u64, integer),
        .number_string => |decimal| std.fmt.parseInt(u64, decimal, 10) catch null,
        else => null,
    };
}

fn isWorkspaceGuide(text: []const u8) bool {
    return std.mem.startsWith(u8, text, "<workspace-instructions source=\"AGENTS.md\">\n") and
        std.mem.endsWith(u8, text, "\n</workspace-instructions>");
}

pub fn noteEntries(arena: std.mem.Allocator, said: []const u8) ![]write.Entry {
    const entries = try arena.alloc(write.Entry, 1);
    entries[0] = .{ .note = try arena.dupe(u8, said) };
    return entries;
}

test "usage displays full vendor records and adds only comparable cache counts" {
    const allocator = std.testing.allocator;
    var arena_state = std.heap.ArenaAllocator.init(allocator);
    defer arena_state.deinit();
    const arena = arena_state.allocator();
    var seen = try Seen.init(allocator, "fixture/model");
    defer seen.deinit();
    const reports = [_][]const u8{
        "{\"type\":\"mei.obs\",\"kind\":\"usage\",\"usage\":{\"input_tokens\":12,\"cache_creation_input_tokens\":76,\"cache_read_input_tokens\":4096,\"cache_creation\":{\"ephemeral_5m_input_tokens\":76}}}",
        "{\"type\":\"mei.obs\",\"kind\":\"usage\",\"usage\":{\"input_tokens\":1160,\"input_tokens_details\":{\"cached_tokens\":1024},\"vendor_counter\":9007199254740993}}",
        "{\"type\":\"mei.obs\",\"kind\":\"usage\",\"usage\":{\"input_tokens\":12,\"output_tokens\":9}}",
        "{\"type\":\"mei.obs\",\"kind\":\"usage\",\"usage\":{\"input_tokens\":4096,\"cache_creation_input_tokens\":0,\"cache_read_input_tokens\":0,\"magpie_cache_unknown\":true}}",
    };
    for (reports) |row| try std.testing.expectEqual(@as(usize, 0), (try seen.line(arena, row, 0)).len);
    const entries = try seen.usageReport(arena);
    try std.testing.expectEqualStrings("Provider usage · 5120/5344 input tokens read from cache across 2/4 reports", entries[0].note);
    for (reports, entries[1..]) |row, entry| try std.testing.expectEqualStrings(row, entry.note);
    seen.reset();
    const empty = try seen.usageReport(arena);
    try std.testing.expectEqualStrings("No provider usage reports in this session", empty[0].note);
}

test "discarded tool waves count once without adding transcript entries" {
    const allocator = std.testing.allocator;
    var arena_state = std.heap.ArenaAllocator.init(allocator);
    defer arena_state.deinit();
    const arena = arena_state.allocator();
    var seen = try Seen.init(allocator, "fixture/model");
    defer seen.deinit();
    const discarded = "{\"type\":\"mei.obs\",\"kind\":\"tool_wave_unpairable\",\"content\":[]}";
    _ = try seen.line(arena, "{\"type\":\"mei.obs\",\"kind\":\"usage\",\"usage\":{\"input_tokens\":100}}", 0);
    try std.testing.expectEqual(@as(usize, 0), (try seen.line(arena, discarded, 0)).len);
    try std.testing.expectEqual(@as(usize, 0), (try seen.line(arena, discarded, 0)).len);
    _ = try seen.line(arena, "{\"type\":\"mei.obs\",\"kind\":\"usage\",\"usage\":{\"input_tokens\":200}}", 0);
    _ = try seen.line(arena, "{\"role\":\"assistant\",\"content\":\"finished\"}", 0);
    var buf: [256]u8 = undefined;
    try std.testing.expectEqualStrings(
        "{\"type\":\"mei.obs\",\"kind\":\"session_usage\",\"steps\":3,\"input\":300,\"missing\":1}",
        try seen.sessionUsage(&buf),
    );
}

pub fn tod(at: u64) ?u32 {
    return if (local_time.local(at)) |t| t.seconds else null;
}

test "a user prompt is shown once and a python call keeps code output and elapsed time" {
    const gpa = std.testing.allocator;
    var seen = try Seen.init(gpa, "model");
    defer seen.deinit();
    var arena_state = std.heap.ArenaAllocator.init(gpa);
    defer arena_state.deinit();
    const arena = arena_state.allocator();
    seen.suppressEcho("hello");
    const echo = try seen.line(arena, "{\"role\":\"user\",\"content\":\"hello\"}", 1);
    try std.testing.expectEqual(@as(usize, 0), echo.len);
    const again = try seen.line(arena, "{\"role\":\"user\",\"content\":\"再次\"}", 2);
    try std.testing.expectEqualStrings("再次", again[0].you.said);
    const assistant = try seen.line(arena, "{\"role\":\"assistant\",\"content\":[{\"type\":\"text\",\"text\":\"running\"},{\"type\":\"tool_use\",\"id\":\"a\",\"name\":\"python\",\"input\":{\"code\":\"print(1)\"}}]}", 1000);
    try std.testing.expectEqualStrings("running", assistant[assistant.len - 1].reply);
    try std.testing.expect(!seen.calling);
    _ = try seen.line(arena, "{\"type\":\"mei.obs\",\"kind\":\"tool_start\",\"id\":\"a\"}", 1000);
    try std.testing.expect(seen.calling);
    const result = try seen.line(arena, "{\"role\":\"user\",\"content\":[{\"type\":\"tool_result\",\"tool_use_id\":\"a\",\"content\":\"1\\n\"}]}", 2500);
    try std.testing.expectEqual(@as(usize, 1), result.len);
    try std.testing.expect(!seen.calling);
    try std.testing.expectEqual(@as(?u64, 1_500_000), result[0].tool.took_us);
    try std.testing.expectEqualStrings("print(1)", seen.bodies.items[seen.bodies.items.len - 1].code);
    try std.testing.expectEqualStrings("1\n", seen.bodies.items[seen.bodies.items.len - 1].output);
    const kept = seen.pending.items.len;
    const missing = seen.takeCode("missing");
    defer seen.release(missing);
    try std.testing.expectEqual(kept, seen.pending.items.len);
}

test "stream deltas stay in the draft until commit" {
    const gpa = std.testing.allocator;
    var seen = try Seen.init(gpa, "model");
    defer seen.deinit();
    seen.begin(10);
    var arena_state = std.heap.ArenaAllocator.init(gpa);
    defer arena_state.deinit();
    const arena = arena_state.allocator();
    const first = try seen.line(arena, "{\"type\":\"mei.stream\",\"kind\":\"delta\",\"text\":\"Hel\"}", 11);
    try std.testing.expectEqual(@as(usize, 0), first.len);
    try std.testing.expectEqualStrings("Hel", seen.draftText());
    const second = try seen.line(arena, "{\"type\":\"mei.stream\",\"kind\":\"delta\",\"text\":\"lo\"}", 12);
    try std.testing.expectEqual(@as(usize, 0), second.len);
    try std.testing.expectEqualStrings("Hello", seen.draftText());
    const committed = try seen.line(arena, "{\"type\":\"mei.stream\",\"kind\":\"commit\"}", 13);
    try std.testing.expect(committed.len >= 1);
    try std.testing.expectEqualStrings("Hello", committed[committed.len - 1].reply);
    try std.testing.expectEqualStrings("", seen.draftText());
}

test "a complete assistant line drops an open draft" {
    const gpa = std.testing.allocator;
    var seen = try Seen.init(gpa, "model");
    defer seen.deinit();
    seen.begin(1);
    var arena_state = std.heap.ArenaAllocator.init(gpa);
    defer arena_state.deinit();
    const arena = arena_state.allocator();
    _ = try seen.line(arena, "{\"type\":\"mei.stream\",\"kind\":\"delta\",\"text\":\"partial\"}", 2);
    try std.testing.expectEqualStrings("partial", seen.draftText());
    const entries = try seen.line(arena, "{\"role\":\"assistant\",\"content\":\"final\"}", 3);
    try std.testing.expectEqualStrings("", seen.draftText());
    try std.testing.expectEqualStrings("final", entries[entries.len - 1].reply);
}

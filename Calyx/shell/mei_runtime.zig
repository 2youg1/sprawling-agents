// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");
const observation = @import("mei_observation.zig");
const mei_process = @import("mei_process.zig");
const mei_session = @import("mei_session.zig");

const CaptureFate = enum { keep, discard };

pub fn submit(ui: anytype, typed: []const u8, at: u64) void {
    std.debug.assert(ui.capture_dir == null);
    std.debug.assert(ui.steer_path == null);
    ui.capture_dir = ui.session.?.captureDirectory(ui.gpa, ui.io, at) catch {
        ui.printNote("create the run capture directory");
        return;
    };
    const steer_path = mei_process.steerPath(ui.gpa, ui.capture_dir.?) catch {
        finishCapture(ui, .discard);
        ui.printNote("allocate the Mei steer path");
        return;
    };
    createEmptySteer(ui.io, steer_path) catch {
        ui.gpa.free(steer_path);
        finishCapture(ui, .discard);
        ui.printNote("create the Mei steer file");
        return;
    };
    ui.steer_path = steer_path;
    for (ui.pending.items) |line| ui.gpa.free(line);
    ui.pending.clearRetainingCapacity();
    ui.seen.begin(at);
    ui.status(.{ .counted = ui.seen.counts() });
    const resume_path = if (ui.session) |*session| session.resumePath() else null;
    switch (mei_process.Process.spawn(ui.gpa, ui.io, &ui.bus, ui.mei_program, typed, resume_path, ui.capture_dir.?, ui.environ)) {
        .ok => |process| ui.process = process,
        .err => |diag| {
            defer ui.gpa.free(diag);
            finishCapture(ui, .discard);
            const arena = ui.frame_arena.allocator();
            const entries = ui.seen.finished(arena, .{ .err = diag }, ui.now()) catch return;
            ui.print(entries);
            ui.touch(true);
            ui.ended();
        },
    }
}

pub fn steer(ui: anytype, typed: []const u8) void {
    const path = ui.steer_path orelse {
        ui.printNote("no running Mei task to steer");
        return;
    };
    appendSteer(ui.gpa, ui.io, path, typed) catch {
        ui.printNote("append the Mei steer");
    };
}

pub fn drain(ui: anytype) void {
    var drained: std.ArrayList(mei_process.Event) = .empty;
    defer drained.deinit(ui.gpa);
    ui.bus.drainInto(&drained);
    for (drained.items) |event| {
        switch (event) {
            .line => |line| onLine(ui, line),
            .finished => |finished| onFinished(ui, finished),
            .git_head => |head| ui.gitHeadArrived(head),
        }
    }
}

fn onLine(ui: anytype, line: []u8) void {
    var recorded = false;
    defer if (!recorded) ui.gpa.free(line);
    var parsed = std.json.parseFromSlice(std.json.Value, ui.gpa, line, .{}) catch null;
    defer if (parsed) |*record| record.deinit();
    const value: std.json.Value = if (parsed) |record| record.value else .null;
    if (journalLine(value)) {
        ui.pending.append(ui.gpa, line) catch return;
        recorded = true;
    }
    const arena = ui.frame_arena.allocator();
    const entries = ui.seen.projectLine(arena, line, value, ui.now()) catch return;
    ui.print(entries);
}

fn journalLine(value: std.json.Value) bool {
    if (value != .object) return false;
    if (observationKind(value)) |kind| {
        for ([_][]const u8{ "image", "system_prompt", "session", "usage" }) |record| {
            if (std.mem.eql(u8, kind, record)) return true;
        }
        return false;
    }
    const role = value.object.get("role") orelse return false;
    return role == .string and
        (std.mem.eql(u8, role.string, "user") or std.mem.eql(u8, role.string, "assistant")) and
        value.object.get("content") != null;
}

fn observationKind(value: std.json.Value) ?[]const u8 {
    if (value != .object) return null;
    const ty = value.object.get("type") orelse return null;
    if (ty != .string or !std.mem.eql(u8, ty.string, "mei.obs")) return null;
    const kind = value.object.get("kind") orelse return null;
    return if (kind == .string) kind.string else null;
}

fn usageLine(allocator: std.mem.Allocator, line: []const u8) bool {
    const parsed = std.json.parseFromSlice(std.json.Value, allocator, line, .{}) catch return false;
    defer parsed.deinit();
    const kind = observationKind(parsed.value) orelse return false;
    return std.mem.eql(u8, kind, "usage");
}

test "system prompt snapshots are journaled without appearing in the transcript" {
    const arena = std.testing.allocator;
    const line = "{\"type\":\"mei.obs\",\"kind\":\"system_prompt\",\"system\":\"<toolchain>Bun 1.3.14</toolchain>\"}";
    const parsed = try std.json.parseFromSlice(std.json.Value, arena, line, .{});
    defer parsed.deinit();
    try std.testing.expect(journalLine(parsed.value));
    var seen = try observation.Seen.init(arena, "fixture/model");
    defer seen.deinit();
    try std.testing.expectEqual(@as(usize, 0), (try seen.line(arena, line, 0)).len);
}

fn onFinished(ui: anytype, finished: mei_process.Finished) void {
    if (ui.process) |*process| {
        process.finish();
        ui.process = null;
    }
    const successful = !ui.lost and !finished.cancelled and finished.result == .ok;
    const capture = storeUsage(ui, successful);
    for (ui.pending.items) |line| ui.gpa.free(line);
    ui.pending.clearRetainingCapacity();
    finishCapture(ui, capture);
    const arena = ui.frame_arena.allocator();
    const at = ui.now();
    const entries = if (finished.cancelled)
        ui.seen.cancelled(arena, at) catch return
    else
        ui.seen.finished(arena, finished.result, at) catch return;
    finished.result.deinit(ui.gpa);
    ui.refreshGit();
    ui.print(entries);
    ui.touch(true);
    ui.ended();
}

fn storeUsage(ui: anytype, successful: bool) CaptureFate {
    const session = if (ui.session) |*session| session else return .discard;
    if (!successful and (ui.lost or session.resumePath() == null)) return .discard;
    var usage_buf: [256]u8 = undefined;
    const usage = ui.seen.sessionUsage(&usage_buf) catch unreachable;
    if (ui.pending.items.len == 0 and successful) return .discard;
    const lines = ui.gpa.alloc([]const u8, ui.pending.items.len + 1) catch {
        ui.printNote("could not save the Mei session statistics");
        return .discard;
    };
    defer ui.gpa.free(lines);
    var count: usize = 0;
    for (ui.pending.items) |line| {
        if (!successful and !usageLine(ui.gpa, line)) continue;
        lines[count] = line;
        count += 1;
    }
    lines[count] = usage;
    const outcome = session.append(lines[0 .. count + 1]);
    switch (outcome) {
        .ok => return if (successful) .keep else .discard,
        .err, .uncertain => |diag| {
            defer diag.deinit(ui.gpa);
            session.deinit();
            ui.session = null;
            ui.printNote(diag.text);
            return if (successful and outcome == .uncertain) .keep else .discard;
        },
    }
}

pub fn stop(ui: anytype) void {
    if (ui.process) |*process| {
        switch (process.requestStop()) {
            .ok => {},
            .err => |failure| {
                defer ui.gpa.free(failure);
                ui.printNote(failure);
            },
        }
    }
}

fn finishCapture(ui: anytype, fate: CaptureFate) void {
    if (ui.steer_path) |path| {
        std.Io.Dir.cwd().deleteFile(ui.io, path) catch {};
        ui.gpa.free(path);
        ui.steer_path = null;
    }
    const path = ui.capture_dir orelse return;
    if (fate == .discard) {
        mei_session.discardCaptureDirectory(ui.io, path) catch |err| {
            const message = std.fmt.allocPrint(ui.gpa, "discard the uncommitted capture directory {s}: {s}", .{ path, @errorName(err) }) catch null;
            if (message) |owned| {
                defer ui.gpa.free(owned);
                ui.printNote(owned);
            }
        };
    }
    ui.gpa.free(path);
    ui.capture_dir = null;
}

fn createEmptySteer(io: std.Io, path: []const u8) !void {
    const file = try std.Io.Dir.cwd().createFile(io, path, .{});
    file.close(io);
}

fn appendSteer(gpa: std.mem.Allocator, io: std.Io, path: []const u8, text: []const u8) !void {
    const line = try std.json.Stringify.valueAlloc(gpa, .{ .text = text }, .{});
    defer gpa.free(line);
    const file = try std.Io.Dir.cwd().openFile(io, path, .{ .mode = .read_write });
    defer file.close(io);
    const end = try file.length(io);
    var buf: [512]u8 = undefined;
    var writer = file.writer(io, &buf);
    try writer.seekTo(end);
    try writer.interface.writeAll(line);
    try writer.interface.writeAll("\n");
    try writer.interface.flush();
}

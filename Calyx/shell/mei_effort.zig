// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");

pub fn currentIndex(current: []const u8, levels: []const []const u8) usize {
    for (levels, 0..) |level, index| {
        if (std.mem.eql(u8, level, current)) return index;
    }
    return 0;
}

pub fn updatedExtra(gpa: std.mem.Allocator, existing: ?[]const u8, effort: []const u8) ![]u8 {
    var arena_state = std.heap.ArenaAllocator.init(gpa);
    defer arena_state.deinit();
    const arena = arena_state.allocator();
    var parsed = try std.json.parseFromSlice(std.json.Value, arena, existing orelse "{}", .{});
    defer parsed.deinit();
    if (parsed.value != .object) return error.InvalidExtra;
    const thinking_type = if (std.mem.eql(u8, effort, "none")) "disabled" else "adaptive";
    var thinking: std.json.ObjectMap = .empty;
    try thinking.put(arena, "type", .{ .string = thinking_type });
    try parsed.value.object.put(arena, "thinking", .{ .object = thinking });
    if (parsed.value.object.getPtr("output_config")) |output| {
        if (output.* != .object) return error.InvalidExtra;
        try output.object.put(arena, "effort", .{ .string = effort });
    } else {
        var output: std.json.ObjectMap = .empty;
        try output.put(arena, "effort", .{ .string = effort });
        try parsed.value.object.put(arena, "output_config", .{ .object = output });
    }
    return std.json.Stringify.valueAlloc(gpa, parsed.value, .{});
}

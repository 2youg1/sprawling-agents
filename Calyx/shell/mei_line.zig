// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");

pub const MAX_BYTES: u64 = 32 * 1024 * 1024;

pub const Error = error{ MessageLineTooLong, OutOfMemory, ReadFailed };

pub fn read(gpa: std.mem.Allocator, reader: *std.Io.Reader, cap: u64) Error!?[]u8 {
    var allocating: std.Io.Writer.Allocating = .init(gpa);
    errdefer allocating.deinit();
    _ = reader.streamDelimiterLimit(&allocating.writer, '\n', .limited(cap +| 1)) catch |err| switch (err) {
        error.StreamTooLong => return error.MessageLineTooLong,
        error.WriteFailed => return error.OutOfMemory,
        error.ReadFailed => return error.ReadFailed,
    };
    if (allocating.written().len == 0) {
        _ = reader.takeByte() catch {
            allocating.deinit();
            return null;
        };
        return @as(?[]u8, try allocating.toOwnedSlice());
    }
    _ = reader.takeByte() catch {};
    const owned = try allocating.toOwnedSlice();
    const kept = std.mem.trimEnd(u8, owned, "\r").len;
    if (kept == owned.len) return @as(?[]u8, owned);
    return @as(?[]u8, gpa.realloc(owned, kept) catch {
        gpa.free(owned);
        return error.OutOfMemory;
    });
}

pub fn tooLong(gpa: std.mem.Allocator, cap: u64, path: ?[]const u8) ![]u8 {
    const mib = cap / (1024 * 1024);
    if (path) |named| {
        return try std.fmt.allocPrint(gpa,
            \\```toml
            \\code = "E_MEI_LINE"
            \\description = "read one Mei message line: it is larger than {d} MiB"
            \\cause = "one JSONL message holds a whole tool result, and a result may carry pictures as base64
            \\path = {s}
            \\value = {d} MiB, the largest line this shell reads"
            \\resolution = "return fewer or smaller pictures in one python call, or read the file instead of printing it; a session log written that way is read again after the change"
            \\```
        , .{ mib, named, mib });
    }
    return try std.fmt.allocPrint(gpa,
        \\```toml
        \\code = "E_MEI_LINE"
        \\description = "read one Mei message line: it is larger than {d} MiB"
        \\cause = "one JSONL message holds a whole tool result, and a result may carry pictures as base64
        \\value = {d} MiB, the largest line this shell reads"
        \\resolution = "return fewer or smaller pictures in one python call, or read the file instead of printing it"
        \\```
    , .{ mib, mib });
}

pub fn failureText(gpa: std.mem.Allocator, failure: anyerror) ![]u8 {
    if (failure == error.MessageLineTooLong) return tooLong(gpa, MAX_BYTES, null);
    return try std.fmt.allocPrint(gpa, "{s}", .{@errorName(failure)});
}

const Fixture = struct {
    dir: std.testing.TmpDir,
    path: []u8,

    fn init(gpa: std.mem.Allocator, io: std.Io, body: []const u8) !Fixture {
        const dir = std.testing.tmpDir(.{});
        const path = try std.fmt.allocPrint(gpa, ".zig-cache/tmp/{s}/lines.txt", .{dir.sub_path});
        errdefer gpa.free(path);
        try std.Io.Dir.cwd().writeFile(io, .{ .sub_path = path, .data = body });
        return .{ .dir = dir, .path = path };
    }

    fn deinit(self: *Fixture, gpa: std.mem.Allocator) void {
        gpa.free(self.path);
        self.dir.cleanup();
    }

    fn reader(self: *Fixture, io: std.Io, buf: []u8) !struct { file: std.Io.File, stream: std.Io.File.Reader } {
        const file = try std.Io.Dir.cwd().openFile(io, self.path, .{});
        return .{ .file = file, .stream = file.readerStreaming(io, buf) };
    }
};

test "a line of exactly the cap is read with and without a delimiter" {
    const gpa = std.testing.allocator;
    const io = std.testing.io;
    var fixture = try Fixture.init(gpa, io, "abcd\nabcd");
    defer fixture.deinit(gpa);

    var buf: [8]u8 = undefined;
    var opened = try fixture.reader(io, &buf);
    defer opened.file.close(io);
    const first = (try read(gpa, &opened.stream.interface, 4)).?;
    defer gpa.free(first);
    try std.testing.expectEqualStrings("abcd", first);
    const second = (try read(gpa, &opened.stream.interface, 4)).?;
    defer gpa.free(second);
    try std.testing.expectEqualStrings("abcd", second);
    try std.testing.expect((try read(gpa, &opened.stream.interface, 4)) == null);
}

test "a line one byte past the cap is refused" {
    const gpa = std.testing.allocator;
    const io = std.testing.io;
    var fixture = try Fixture.init(gpa, io, "abcde");
    defer fixture.deinit(gpa);

    var buf: [8]u8 = undefined;
    var opened = try fixture.reader(io, &buf);
    defer opened.file.close(io);
    try std.testing.expectError(error.MessageLineTooLong, read(gpa, &opened.stream.interface, 4));
}

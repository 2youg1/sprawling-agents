// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");
const activity = @import("activity.zig");
const Writer = std.Io.Writer;

const width = 164;
const height = 44;
const Pixel = [4]u8;
const pixels_len = width * height * @sizeOf(Pixel);
pub const patch_capacity = (pixels_len + 1024) * 2;
const ink: [3]u8 = .{ 145, 165, 153 };

pub fn supported(env: *const std.process.Environ.Map) bool {
    if (env.get("TMUX") != null or env.get("STY") != null) return false;
    const term = env.get("TERM") orelse return false;
    if (std.mem.eql(u8, term, "xterm-kitty") or std.mem.eql(u8, term, "xterm-ghostty")) return true;
    return std.mem.eql(u8, term, "xterm-256color") and
        std.mem.eql(u8, env.get("TERM_PROGRAM") orelse "", "ghostty");
}

pub fn clear(out: *Writer, id: u32) Writer.Error!void {
    try out.print("\x1b_Ga=d,d=I,i={d},q=2;\x1b\\", .{id});
}

pub fn draw(out: *Writer, id: u32, mark: activity.Mark, visual: activity.Visual) Writer.Error!void {
    var image: Image = .{};
    image.paint(visual);
    var buffer: [pixels_len + 1024]u8 = undefined;
    var compressed: Writer = .fixed(&buffer);
    const flate = std.compress.flate;
    var window: [flate.max_window_len]u8 = undefined;
    var deflate = try flate.Compress.init(&compressed, &window, .zlib, .fastest);
    try deflate.writer.writeAll(std.mem.asBytes(&image.pixels));
    try deflate.finish();

    try out.print("\x1b7\x1b[{d};{d}H", .{ mark.point.row + 1, mark.point.column + 1 });
    const bytes = compressed.buffered();
    const chunk_size = 3072;
    const first = bytes[0..@min(chunk_size, bytes.len)];
    try out.print("\x1b_Ga=T,i={d},f=32,o=z,s={d},v={d},c={d},r={d},C=1,q=2,m={d};", .{
        id, width, height, mark.area.columns, mark.area.rows, @intFromBool(first.len < bytes.len),
    });
    try chunk(out, first);
    var rest = bytes[first.len..];
    while (rest.len > 0) {
        const next = rest[0..@min(chunk_size, rest.len)];
        try out.print("\x1b_Gm={d},q=2;", .{@intFromBool(next.len < rest.len)});
        try chunk(out, next);
        rest = rest[next.len..];
    }
    try out.writeAll("\x1b8");
}

fn chunk(out: *Writer, bytes: []const u8) Writer.Error!void {
    var encoded: [4096]u8 = undefined;
    try out.writeAll(std.base64.standard.Encoder.encode(&encoded, bytes));
    try out.writeAll("\x1b\\");
}

const Point = @Vector(2, f32);

const Image = struct {
    pixels: [height][width]Pixel = @splat(@splat(ink ++ .{0})),

    fn paint(self: *Image, visual: activity.Visual) void {
        const time = visual.time;
        switch (visual.phase) {
            .thinking => self.waves(if (time.still) 0 else time.now, 1),
            .running => self.gather(time.now, time.age, time.still),
            .done, .failed => {
                const left = gather_ms -| time.worked;
                const landing_ms: u64 = @min(left, 160);
                if (!time.still and time.age < landing_ms) {
                    return self.gather(time.now +| time.worked, time.worked + left * time.age / landing_ms, false);
                }
                const t = if (time.still) 1 else smooth(
                    @as(f32, @floatFromInt(time.age -| landing_ms)) / @as(f32, @floatFromInt(activity.ending_ms - landing_ms)),
                );
                self.finish(visual.phase, workPose(time.worked, 1), t);
            },
        }
    }

    fn gather(self: *Image, now: u64, age: u64, still: bool) void {
        const land = if (still) 1 else smooth(@as(f32, @floatFromInt(age)) / gather_ms);
        if (land < 1) self.waves(now, 1 - land);
        self.work(workPose(if (still) 0 else age, land), land);
    }

    fn blend(self: *Image, x: usize, y: usize, alpha: f32) void {
        const pixel = &self.pixels[y][x];
        const old = @as(f32, @floatFromInt(pixel[3])) / 255;
        pixel[3] = @intFromFloat(@round((old + (1 - old) * alpha) * 255));
    }

    fn rect(self: *Image, start: Point, end: Point, alpha: f32) void {
        const xs = limits(start[0], end[0], width);
        const ys = limits(start[1], end[1], height);
        for (ys.from..ys.to) |row| {
            const y: f32 = @floatFromInt(row);
            const coverage = overlap(y, start[1], end[1]);
            for (xs.from..xs.to) |column| {
                const x: f32 = @floatFromInt(column);
                self.blend(column, row, alpha * coverage * overlap(x, start[0], end[0]));
            }
        }
    }

    fn line(self: *Image, start: Point, end: Point, alpha: f32) void {
        const radius = 0.825;
        const xs = limits(@min(start[0], end[0]) - 1.5, @max(start[0], end[0]) + 1.5, width);
        const ys = limits(@min(start[1], end[1]) - 1.5, @max(start[1], end[1]) + 1.5, height);
        const axis = end - start;
        const length = @reduce(.Add, axis * axis);
        for (ys.from..ys.to) |row| for (xs.from..xs.to) |column| {
            const point: Point = .{ @as(f32, @floatFromInt(column)) + 0.5, @as(f32, @floatFromInt(row)) + 0.5 };
            const along = if (length > 0) bound(@reduce(.Add, (point - start) * axis) / length) else 0;
            const delta = point - (start + axis * @as(Point, @splat(along)));
            const distance = @sqrt(@reduce(.Add, delta * delta));
            self.blend(column, row, alpha * bound(radius + 0.5 - distance));
        };
    }

    fn waves(self: *Image, now: u64, fade: f32) void {
        const layers = [_]struct { crest: f32, depth: f32, rise: f32, shift: f32, speed: f32, opacity: f32 }{
            .{ .crest = 8, .depth = 15, .rise = 4.7, .shift = 0.12, .speed = 0.105, .opacity = 0.25 },
            .{ .crest = 15, .depth = 16, .rise = 5.8, .shift = 0.31, .speed = 0.129, .opacity = 0.43 },
            .{ .crest = 22, .depth = 13, .rise = 4.3, .shift = 0.52, .speed = 0.153, .opacity = 0.68 },
        };
        const seconds = @as(f32, @floatFromInt(now % 20_000_000)) / 1000;
        for (layers) |layer| {
            for (0..50) |i| {
                const x = 3 + @as(f32, @floatFromInt(i)) * 3.2;
                const across = x / width;
                const taper = std.math.pow(f32, @sin(std.math.pi * across), 0.72);
                const phase = (across * 1.3 + layer.shift - seconds * layer.speed) * (2 * std.math.pi);
                const crest = layer.rise * (0.82 * @sin(phase) + 0.18 * @sin(phase * 2.05 + 0.3)) * (0.65 + 0.35 * taper);
                const top = mix(23, layer.crest - crest, fade);
                const bottom = mix(23, layer.crest + layer.depth - crest * 0.38, fade);
                self.rect(.{ x, top }, .{ x + 1.15, bottom }, fade * taper * layer.opacity * 0.64);
            }
        }
    }

    fn work(self: *Image, pose: Pose, land: f32) void {
        self.echo(pose, 0, land);
        self.line(.{ pose.x, pose.top }, .{ pose.x, pose.bottom }, 0.86 * land);
    }

    fn echo(self: *Image, pose: Pose, t: f32, land: f32) void {
        const span = pose.echo * (1 - t);
        if (span <= 0) return;
        const x = mix(pose.x - 5, pose.x - 1, t);
        self.line(.{ x, 22 - span / 2 }, .{ x, 22 + span / 2 }, 0.39 * land);
    }

    fn finish(self: *Image, phase: activity.Phase, pose: Pose, t: f32) void {
        self.echo(pose, t, 1);
        if (phase == .done) {
            const joint: Point = .{ mix(pose.x, 148, t), mix(22, 26.5, t) };
            self.line(.{ mix(pose.x, 143, t), mix(pose.top, 21.5, t) }, joint, 0.86);
            self.line(joint, .{ mix(pose.x, 157, t), mix(pose.bottom, 17, t) }, 0.86);
            return;
        }
        const split = smooth((t - 0.14) / 0.86);
        if (split == 0) {
            self.line(.{ pose.x, pose.top }, .{ pose.x, pose.bottom }, 0.86);
            return;
        }
        const seam = mix(pose.top, pose.bottom, 0.72);
        self.line(.{ pose.x, mix(pose.top, 14.5, split) }, .{ pose.x, mix(seam, 23.5, split) }, 0.86);
        self.line(.{ pose.x, mix(seam, 28.8, split) }, .{ pose.x, mix(pose.bottom, 29.8, split) }, 0.86);
    }
};

const gather_ms = 650;
const Pose = struct { x: f32, top: f32, bottom: f32, echo: f32 };

fn workPose(age: u64, land: f32) Pose {
    const phase = @as(f32, @floatFromInt((age -| gather_ms) % 2600)) / 2600;
    const swing = @sin(std.math.pi * bound(phase / 0.66));
    const press = swing * swing;
    const span = mix(24, 17 - 5 * press, land);
    return .{ .x = mix(147, 154, land), .top = 22 - span / 2, .bottom = 22 + span / 2, .echo = (9 + 4 * press) * land };
}

fn limits(first: f32, last: f32, extent: usize) struct { from: usize, to: usize } {
    const end: f32 = @floatFromInt(extent);
    return .{ .from = @intFromFloat(@max(0, @floor(first))), .to = @intFromFloat(@min(end, @ceil(last))) };
}

fn overlap(pixel: f32, first: f32, last: f32) f32 {
    return @max(0, @min(pixel + 1, last) - @max(pixel, first));
}

fn mix(from: f32, to: f32, t: f32) f32 {
    return from + (to - from) * t;
}

fn bound(x: f32) f32 {
    return @min(1, @max(0, x));
}

fn smooth(x: f32) f32 {
    const t = bound(x);
    return t * t * (3 - 2 * t);
}

test "native wave pixels are transparent between strokes and follow the sampled time" {
    var start: Image = .{};
    var later: Image = .{};
    start.paint(.sample(.thinking, 0, 0, 0, false));
    later.paint(.sample(.thinking, 1950, 1950, 0, false));
    try std.testing.expect(!std.mem.eql(u8, std.mem.asBytes(&start.pixels), std.mem.asBytes(&later.pixels)));
    var inked: usize = 0;
    for (start.pixels) |row| for (row) |pixel| {
        try std.testing.expect(pixel[3] < 192);
        if (pixel[3] != 0) inked += 1;
    };
    try std.testing.expect(inked > 1500 and inked < width * height / 2);
}

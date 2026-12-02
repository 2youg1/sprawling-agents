// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const std = @import("std");
const leaf = @import("leaf");
const write = leaf.write;
const host_mod = @import("host.zig");
const editor_mod = @import("editor.zig");
const language = @import("language.zig");
const menu_mod = @import("menu.zig");
const screen_mod = @import("screen.zig");
const termio = @import("termio.zig");
const lifecycle = @import("lifecycle.zig");

const History = @import("quiet_history.zig").History;
const face_look_ms: i32 = 100;
const pairing_feedback_ms = 4000;
const Pairing = union(enum) { idle, pending: u32, visible: [32]u8, failed };

pub const RunMode = enum { tty, dry };

pub fn run(
    gpa: std.mem.Allocator,
    config: *const host_mod.CityConfig,
    host: *const host_mod.Host,
    mode: RunMode,
) i32 {
    const ui = gpa.create(Ui) catch return 1;
    ui.init(gpa, config, host) catch {
        gpa.destroy(ui);
        return 1;
    };
    defer {
        ui.deinit();
        gpa.destroy(ui);
    }
    return ui.loop(mode);
}

export fn calyx_city_ui_run(config: *const host_mod.CityConfig, host: *const host_mod.Host) i32 {
    return run(std.heap.c_allocator, config, host, .tty);
}

const Ui = struct {
    gpa: std.mem.Allocator,
    host: *const host_mod.Host,
    config: *const host_mod.CityConfig,
    editor: editor_mod.Editor,
    screen: screen_mod.Screen,
    shown: lifecycle.Face = .opening,
    menu: ?menu_mod.Menu = null,
    transient: ?[]u8 = null,
    pairing: Pairing = .idle,
    pairing_request: u32 = 0,
    pairing_feedback: ?struct { text: []u8, expires: u64 } = null,
    keyboard_flags: u16 = 0,
    live: host_mod.LiveMeta = .{},
    live_bytes: []u8 = &.{},
    history: History,
    frame_arena: std.heap.ArenaAllocator,
    asking: ?u64 = null,
    hinted: bool = false,
    lost: bool = false,
    dry: bool = false,
    poll_buf: []u8 = &.{},
    stdin_scratch: [4096]u8 = undefined,

    fn init(self: *Ui, gpa: std.mem.Allocator, config: *const host_mod.CityConfig, host: *const host_mod.Host) !void {
        self.gpa = gpa;
        self.host = host;
        self.config = config;
        self.editor = .{ .allocator = gpa };
        self.screen = .{ .gpa = gpa };
        self.shown = .opening;
        self.menu = null;
        self.transient = null;
        self.pairing = .idle;
        self.pairing_request = 0;
        self.pairing_feedback = null;
        self.keyboard_flags = 0;
        self.live = .{};
        self.live_bytes = &.{};
        self.history = .{ .allocator = gpa };
        self.frame_arena = .init(gpa);
        self.asking = null;
        self.hinted = false;
        self.lost = false;
        self.dry = false;
        self.poll_buf = &.{};
        errdefer self.frame_arena.deinit();
        self.poll_buf = try gpa.alloc(u8, 64 * 1024);
    }

    fn deinit(self: *Ui) void {
        self.editor.deinit();
        self.screen.deinit();
        self.clearMenu();
        if (self.transient) |t| self.gpa.free(t);
        self.clearPairingFeedback();
        self.gpa.free(self.live_bytes);
        self.history.clear();
        self.frame_arena.deinit();
        if (self.poll_buf.len > 0) self.gpa.free(self.poll_buf);
        self.* = undefined;
    }

    fn loop(self: *Ui, mode: RunMode) i32 {
        self.dry = mode == .dry;
        defer {
            if (!self.dry) _ = self.screen.giveBack();
        }
        if (!self.dry) {
            if (self.screen.take("sprawling · closing this window stops it", .steady_bar) == .lost) {
                self.host.tell(self.host.ctx, @backingInt(host_mod.LifecycleEvent.terminal_lost), 0);
                return 1;
            }
        }

        const url = host_mod.urlOf(self.config);
        const city = host_mod.cityOf(self.config);
        const address = stripUrl(url);
        {
            const banner = [_]write.Entry{.{ .banner = .{
                .city = city,
                .address = address,
                .url = url,
            } }};
            self.print(&banner);
        }

        const surface: lifecycle.Face = if (self.config.surface == 1) .quiet_host else .cli;
        self.turnTo(surface);

        var stdin_filled: usize = 0;
        var input_burst: usize = 0;

        while (true) {
            if (self.lost) return 1;
            if (self.shown == .gone) return 0;

            if (self.dry or input_burst == 64 or (stdin_filled == 0 and !termio.waitReadable(0))) {
                self.drainHost();
                self.expirePairingFeedback();
                input_burst = 0;
            }
            if (self.dry) return 0;
            if (self.lost or self.shown == .gone) continue;
            if (stdin_filled == 0 and !termio.waitReadable(face_look_ms)) continue;
            input_burst += 1;

            const event = termio.readEvent(&self.stdin_scratch, &stdin_filled) catch {
                self.lost = true;
                self.host.tell(self.host.ctx, @backingInt(host_mod.LifecycleEvent.terminal_lost), 0);
                continue;
            } orelse continue;

            if (self.handleEvent(event)) |_| return 0;
        }
    }

    fn drainHost(self: *Ui) void {
        var guard: usize = 0;
        while (guard < 64) : (guard += 1) {
            var written: usize = 0;
            const kind_u = self.host.poll(self.host.ctx, self.poll_buf.ptr, self.poll_buf.len, &written);
            const kind: host_mod.HostEventKind = std.enums.fromInt(host_mod.HostEventKind, kind_u) orelse .empty;
            if (kind == .empty) return;
            if (written > self.poll_buf.len) {
                self.poll_buf = self.gpa.realloc(self.poll_buf, written) catch {
                    self.host.tell(self.host.ctx, @backingInt(host_mod.LifecycleEvent.terminal_lost), 0);
                    self.lost = true;
                    return;
                };
                continue;
            }
            const payload = self.poll_buf[0..written];
            switch (kind) {
                .empty => return,
                .face => self.onFace(payload),
                .notice => self.onNotice(payload),
                .pairing => self.onPairing(payload),
                .entries => self.onEntries(payload),
                .live_meta => self.onLiveMeta(payload),
                .asking => self.onAsking(payload),
                .lost => {
                    self.screen.cut();
                    self.host.tell(self.host.ctx, @backingInt(host_mod.LifecycleEvent.terminal_lost), 0);
                    self.lost = true;
                    return;
                },
            }
        }
    }

    fn onFace(self: *Ui, payload: []const u8) void {
        if (payload.len < @sizeOf(host_mod.FaceBytes)) return;
        var face: host_mod.FaceBytes = undefined;
        @memcpy(std.mem.asBytes(&face), payload[0..@sizeOf(host_mod.FaceBytes)]);
        const next: lifecycle.Face = switch (@as(host_mod.FaceTag, @fromBackingInt(@intCast(face.tag)))) {
            .opening => .opening,
            .cli => .cli,
            .quiet_host => .quiet_host,
            .headless => .headless,
            .stopping => .{ .stopping = .{
                .mode = if (face.mode == 1) .interrupt else .drain,
                .sinks = if (face.sinks == 1) .cut else .held,
            } },
            .gone => .{ .gone = if (face.handoff == 1) .skipped else .written },
        };
        if (!std.meta.eql(next, self.shown)) self.turnTo(next);
    }

    fn onNotice(self: *Ui, payload: []const u8) void {
        if (self.screen.isQuiet()) {
            if (self.transient) |t| self.gpa.free(t);
            self.transient = self.gpa.dupe(u8, payload) catch null;
            self.quiet();
        } else {
            self.note(payload);
        }
    }

    fn onAsking(self: *Ui, payload: []const u8) void {
        if (payload.len < 8) return;
        var raw: [8]u8 = undefined;
        @memcpy(&raw, payload[0..8]);
        self.asking = std.mem.readInt(u64, &raw, .little);
        self.redraw(&.{});
    }

    fn onPairing(self: *Ui, payload: []const u8) void {
        if (self.shown != .quiet_host or self.pairing != .pending or payload.len < 5) return;
        const request = std.mem.readInt(u32, payload[0..4], .little);
        if (self.pairing.pending != request) return;
        const body = payload[5..];
        self.pairing = .failed;
        if (payload[4] == 0 and validPairingCode(body)) {
            self.pairing = .{ .visible = body[0..32].* };
            self.quiet();
        } else {
            self.showPairingFeedback(if (payload[4] == 1) body else "Could not issue a pairing code");
        }
    }

    fn hidePairing(self: *Ui) void {
        if (self.pairing == .idle) return;
        const visible = self.pairing == .visible;
        self.pairing = .idle;
        if (visible) self.quiet();
    }

    fn clearPairingFeedback(self: *Ui) void {
        if (self.pairing_feedback) |feedback| self.gpa.free(feedback.text);
        self.pairing_feedback = null;
    }

    fn showPairingFeedback(self: *Ui, text: []const u8) void {
        self.clearPairingFeedback();
        const owned = self.gpa.dupe(u8, text) catch return;
        self.pairing_feedback = .{ .text = owned, .expires = termio.monotonicMs() + pairing_feedback_ms };
        self.quiet();
    }

    fn expirePairingFeedback(self: *Ui) void {
        const feedback = self.pairing_feedback orelse return;
        if (termio.monotonicMs() < feedback.expires) return;
        self.clearPairingFeedback();
        self.quiet();
    }

    fn copyPairing(self: *Ui, k: termio.Key) void {
        if (self.pairing != .visible) return;
        const click = k.code.click;
        if (click.release or click.button & ~@as(u16, 28) != 0) return;
        if (!self.screen.pairingHit(click.row, click.column)) return;
        termio.copyPairingCode(&self.pairing.visible) catch {
            self.showPairingFeedback("Could not copy pairing code");
            return;
        };
        self.showPairingFeedback(if (@import("builtin").os.tag == .windows) "Pairing code copied" else "Pairing code sent to clipboard");
    }

    fn onEntries(self: *Ui, payload: []const u8) void {
        _ = self.frame_arena.reset(.retain_capacity);
        const arena = self.frame_arena.allocator();
        const entries = host_mod.readEntries(arena, payload) catch {
            self.note("  the console dropped a malformed host frame");
            return;
        };
        self.print(entries);
    }

    fn onLiveMeta(self: *Ui, payload: []const u8) void {
        if (std.mem.eql(u8, payload, self.live_bytes)) return;
        const owned = self.gpa.dupe(u8, payload) catch return;
        const live = host_mod.LiveMeta.read(owned) catch {
            self.gpa.free(owned);
            return;
        };
        self.gpa.free(self.live_bytes);
        self.live_bytes = owned;
        self.live = live;
        if (self.shown == .cli or self.shown == .stopping) self.redraw(&.{});
    }

    fn turnTo(self: *Ui, next: lifecycle.Face) void {
        if (self.shown == .quiet_host and next != .quiet_host) {
            self.pairing = .idle;
            self.clearPairingFeedback();
            self.keyboard_flags = 0;
        }
        self.shown = next;
        switch (next) {
            .quiet_host => {
                self.quiet();
            },
            .cli => {
                if (self.transient) |t| {
                    self.gpa.free(t);
                    self.transient = null;
                }
                if (!self.dry) self.drawn(self.screen.leaveQuiet());
                if (self.lost) return;
                var entries: [History.capacity]write.Entry = undefined;
                self.redraw(self.history.ordered(&entries));
                self.history.clear();
            },
            .stopping => |s| {
                if (s.sinks == .cut) {
                    self.screen.cut();
                } else {
                    const msg: []const u8 = switch (s.mode) {
                        .drain => "  sprawling is closing; the runs under way finish first (/quit again stops them now)",
                        .interrupt => "  sprawling is closing; the runs under way stop at their next safe point",
                    };
                    self.onNotice(msg);
                }
            },
            .opening, .headless, .gone => {},
        }
    }

    fn handleEvent(self: *Ui, event: termio.Event) ?u8 {
        switch (event) {
            .key => |k| {
                self.onKey(k);
            },
            .paste => |pasted| {
                if (self.shown == .cli or self.shown == .stopping) {
                    self.editor.paste(pasted) catch {};
                    self.refilter();
                    self.redraw(&.{});
                }
            },
            .resize => {
                if (self.shown == .quiet_host) self.quiet() else self.redraw(&.{});
            },
            .keyboard_flags => |flags| if (self.shown == .quiet_host) {
                self.keyboard_flags = flags;
                if (!termio.quietKeyReleases(flags)) self.hidePairing();
            },
            .focus_lost => self.hidePairing(),
            .lost => {
                self.screen.cut();
                self.host.tell(self.host.ctx, @backingInt(host_mod.LifecycleEvent.terminal_lost), 0);
                self.lost = true;
            },
        }
        return null;
    }

    fn onKey(self: *Ui, k: termio.Key) void {
        if (k.phase == .release) {
            if (isG(k) or (k.code == .control and !k.modifiers.control)) self.hidePairing();
            return;
        }
        if (self.shown == .quiet_host) {
            switch (k.code) {
                .enter => {
                    if (k.phase != .press) return;
                    const url = host_mod.urlOf(self.config);
                    _ = self.host.open_paired(self.host.ctx, url.ptr, url.len);
                    return;
                },
                .click => return self.copyPairing(k),
                else => {},
            }
            if (isG(k) and k.modifiers.control and !k.modifiers.alt and !k.modifiers.shift and !k.modifiers.other) {
                if (k.phase != .press or self.pairing != .idle) return;
                if (!k.tracks_hold or !termio.quietKeyReleases(self.keyboard_flags)) {
                    self.showPairingFeedback("Pairing needs terminal key release support");
                    return;
                }
                self.pairing_request +%= 1;
                self.pairing = .{ .pending = self.pairing_request };
                self.host.tell(self.host.ctx, @backingInt(host_mod.LifecycleEvent.pair_code), self.pairing_request);
                return;
            }
        }
        if (k.modifiers.control) {
            if (k.code == .char and k.code.char == 'c' and !self.hinted) {
                self.hinted = true;
                self.onNotice("  复制请先选中文字；关闭城市用 /quit");
            }
            return;
        }
        switch (self.shown) {
            .quiet_host => if (k.code == .esc and k.phase == .press) {
                self.hidePairing();
                self.host.tell(self.host.ctx, @backingInt(host_mod.LifecycleEvent.back), 0);
            },
            .stopping => |s| {
                if (self.screen.isQuiet()) return;
                if (s.sinks == .cut) return;
                self.typing(k);
            },
            .cli => self.typing(k),
            .opening, .headless, .gone => {},
        }
    }

    fn typing(self: *Ui, k: termio.Key) void {
        if (self.asking) |going| {
            self.answerQuit(k, going);
            return;
        }
        if (self.menu != null and self.inMenu(k)) return;
        if (k.code == .enter and !k.modifiers.shift) {
            self.enter();
            return;
        }
        if (k.code == .esc) {
            self.escape();
            return;
        }
        if (k.code == .tab) {
            self.complete();
            return;
        }
        if (editing(k)) |edit| {
            self.editor.apply(edit) catch {};
            self.refilter();
            self.redraw(&.{});
        }
    }

    fn answerQuit(self: *Ui, k: termio.Key, going: u64) void {
        const event: ?host_mod.LifecycleEvent = if (k.code == .enter)
            .quit_drain
        else if (k.code == .char and k.code.char == 'n')
            .quit_interrupt
        else if (k.code == .esc)
            null
        else
            return;
        self.asking = null;
        if (event) |ev| {
            self.redraw(&.{});
            self.host.tell(self.host.ctx, @backingInt(ev), 0);
        } else {
            var buf: [96]u8 = undefined;
            const msg = std.fmt.bufPrint(&buf, "  the city keeps serving; {d} runs go on", .{going}) catch return;
            self.note(msg);
        }
    }

    fn inMenu(self: *Ui, k: termio.Key) bool {
        const open = self.menu orelse return false;
        _ = open;
        const menu = &self.menu.?;
        if (k.code == .tab or k.code == .down) {
            menu.next();
        } else if (k.code == .back_tab or k.code == .up) {
            menu.previous();
        } else if (k.code == .esc) {
            self.clearMenu();
        } else if (k.code == .enter) {
            const fit = menu.chosenFit() orelse return false;
            self.editor.set(fit.line) catch {};
            const then = fit.then;
            self.clearMenu();
            if (then == .carry) self.enter();
        } else return false;
        self.redraw(&.{});
        return true;
    }

    fn enter(self: *Ui) void {
        const typed = self.editor.enter() catch {
            self.redraw(&.{});
            return;
        } orelse {
            self.redraw(&.{});
            return;
        };
        defer self.gpa.free(typed);
        if (std.mem.trim(u8, typed, &std.ascii.whitespace).len == 0) {
            self.redraw(&.{});
            return;
        }
        self.clearMenu();
        self.host.carry_line(self.host.ctx, typed.ptr, typed.len);
        self.redraw(&.{});
    }

    fn escape(self: *Ui) void {
        if (!self.editor.isEmpty()) {
            self.editor.apply(.clear) catch {};
            self.clearMenu();
            self.redraw(&.{});
            return;
        }
        const stop = language.Slash.stop.spelling();
        self.host.carry_line(self.host.ctx, stop.ptr, stop.len);
    }

    fn complete(self: *Ui) void {
        const typed = self.editor.textOwned() catch return;
        defer self.gpa.free(typed);
        self.clearMenu();
        if (!std.mem.startsWith(u8, typed, "/")) {
            self.redraw(&.{});
            return;
        }
        const fits = menu_mod.verbs(self.gpa, typed) catch {
            self.redraw(&.{});
            return;
        };
        self.menu = menu_mod.Menu.of(fits);
        self.redraw(&.{});
    }

    fn refilter(self: *Ui) void {
        if (self.menu == null) return;
        const typed = self.editor.textOwned() catch return;
        defer self.gpa.free(typed);
        self.clearMenu();
        if (!std.mem.startsWith(u8, typed, "/")) return;
        const fits = menu_mod.verbs(self.gpa, typed) catch return;
        self.menu = menu_mod.Menu.of(fits);
    }

    fn clearMenu(self: *Ui) void {
        if (self.menu) |*m| {
            menu_mod.freeVerbs(self.gpa, m.fits);
            self.menu = null;
        }
    }

    fn quiet(self: *Ui) void {
        if (self.dry) return;
        const written = self.screen.quiet(.{
            .url = host_mod.urlOf(self.config),
            .code = if (self.pairing == .visible) &self.pairing.visible else "",
            .key = host_mod.tokenOf(self.config),
            .transient = if (self.pairing_feedback) |feedback|
                feedback.text
            else if (self.transient) |t|
                std.mem.trim(u8, t, &std.ascii.whitespace)
            else
                null,
        });
        self.drawn(written);
    }

    fn note(self: *Ui, said: []const u8) void {
        _ = self.frame_arena.reset(.retain_capacity);
        const arena = self.frame_arena.allocator();
        const entries = arena.alloc(write.Entry, 1) catch return;
        entries[0] = .{ .note = arena.dupe(u8, said) catch return };
        self.print(entries);
    }

    fn print(self: *Ui, entries: []const write.Entry) void {
        if (self.screen.isQuiet()) {
            for (entries) |entry| self.history.append(entry) catch continue;
            return;
        }
        self.redraw(entries);
    }

    fn redraw(self: *Ui, entries: []const write.Entry) void {
        if (self.dry) return;
        const typed = self.editor.textOwned() catch return;
        defer self.gpa.free(typed);
        const placeholder: []const u8 = "to the city…";
        var calling_buf: [1]write.Calling = undefined;
        const calling: []const write.Calling = if (self.live.calling_name.len > 0) blk: {
            calling_buf[0] = .{ .name = self.live.calling_name, .subject = self.live.calling_subject };
            break :blk calling_buf[0..1];
        } else &.{};

        var menu_buf: [5]menu_mod.Choice = undefined;
        var menu_choices: [5]write.Choice = undefined;
        const menu_live: ?write.Menu = if (self.menu) |*m| blk: {
            const win = m.window(&menu_buf);
            const shown = win[0];
            var i: usize = 0;
            while (i < shown.len and i < menu_choices.len) : (i += 1) {
                menu_choices[i] = .{
                    .spelling = shown[i].spelling,
                    .takes = shown[i].takes,
                    .summary = shown[i].summary,
                };
            }
            break :blk .{ .shown = menu_choices[0..shown.len], .chosen = win[1], .more = win[2] };
        } else null;

        const live: ?write.Live = switch (self.shown) {
            .cli, .stopping => .{
                .waiting = if (self.live.waiting.len > 0) .{
                    .what = self.live.waiting,
                    .more = self.live.waiting_more,
                } else null,
                .working = if (self.live.working_since) |since| .{
                    .resident = if (self.live.room.len > 0) self.live.room else "city",
                    .since = since,
                } else null,
                .calling = calling,
                .asking = self.asking,
                .composer = .{
                    .typed = typed,
                    .cursor = self.editor.cursorAt(),
                    .placeholder = placeholder,
                    .room = if (self.live.room.len > 0) self.live.room else "city",
                    .offer = self.live.offer,
                },
                .menu = menu_live,
            },
            else => null,
        };
        self.drawn(self.screen.frameEntries(entries, live));
    }

    fn drawn(self: *Ui, written: screen_mod.Written) void {
        if (written == .lost) {
            self.lost = true;
            self.host.tell(self.host.ctx, @backingInt(host_mod.LifecycleEvent.terminal_lost), 0);
        }
    }
};

fn stripUrl(url: []const u8) []const u8 {
    var s = url;
    if (std.mem.startsWith(u8, s, "http://")) s = s["http://".len..];
    if (std.mem.startsWith(u8, s, "https://")) s = s["https://".len..];
    return std.mem.trimEnd(u8, s, "/");
}

fn editing(key: termio.Key) ?editor_mod.Edit {
    const alt = key.modifiers.alt;
    return switch (key.code) {
        .enter => if (key.modifiers.shift) .newline else null,
        .char => |ch| if (!alt) .{ .insert = ch } else null,
        .backspace => if (alt) .delete_word else .backspace,
        .delete => .delete,
        .left => if (alt) .word_left else .left,
        .right => if (alt) .word_right else .right,
        .home => .home,
        .end => .end,
        .up => .older,
        .down => .newer,
        else => null,
    };
}

fn isG(key: termio.Key) bool {
    return key.code == .char and (key.base_layout orelse key.code.char) == 'g';
}

fn validPairingCode(code: []const u8) bool {
    if (code.len != 32) return false;
    for (code) |byte| {
        switch (byte) {
            '0'...'9', 'a'...'f' => {},
            else => return false,
        }
    }
    return true;
}

const StubHost = struct {
    gpa: std.mem.Allocator,
    events: std.ArrayList(Queued) = .empty,
    tells: std.ArrayList(Tell) = .empty,
    lines: std.ArrayList([]u8) = .empty,
    opened: usize = 0,

    const Queued = struct { kind: host_mod.HostEventKind, bytes: []u8 };
    const Tell = struct { event: u32, arg: u32 };

    fn deinit(self: *StubHost) void {
        for (self.events.items) |e| self.gpa.free(e.bytes);
        self.events.deinit(self.gpa);
        self.tells.deinit(self.gpa);
        for (self.lines.items) |l| self.gpa.free(l);
        self.lines.deinit(self.gpa);
    }

    fn pushFace(self: *StubHost, tag: host_mod.FaceTag) !void {
        var face = host_mod.FaceBytes{
            .tag = @backingInt(tag),
            .mode = 0,
            .sinks = 0,
            .handoff = 0,
        };
        const bytes = try self.gpa.dupe(u8, std.mem.asBytes(&face));
        try self.events.append(self.gpa, .{ .kind = .face, .bytes = bytes });
    }

    fn pushNotice(self: *StubHost, text: []const u8) !void {
        try self.events.append(self.gpa, .{ .kind = .notice, .bytes = try self.gpa.dupe(u8, text) });
    }

    fn pushPairing(self: *StubHost, id: u32, status: u8, body: []const u8) !void {
        const bytes = try self.gpa.alloc(u8, 5 + body.len);
        errdefer self.gpa.free(bytes);
        std.mem.writeInt(u32, bytes[0..4], id, .little);
        bytes[4] = status;
        @memcpy(bytes[5..], body);
        try self.events.append(self.gpa, .{ .kind = .pairing, .bytes = bytes });
    }

    fn pushAsking(self: *StubHost, going: u64) !void {
        var raw: [8]u8 = undefined;
        std.mem.writeInt(u64, &raw, going, .little);
        try self.events.append(self.gpa, .{ .kind = .asking, .bytes = try self.gpa.dupe(u8, &raw) });
    }

    fn pushEntries(self: *StubHost, notes: []const []const u8) !void {
        const bytes = try host_mod.encodeNotes(self.gpa, notes);
        try self.events.append(self.gpa, .{ .kind = .entries, .bytes = bytes });
    }

    fn asHost(self: *StubHost) host_mod.Host {
        return .{
            .ctx = self,
            .poll = poll,
            .tell = tell,
            .carry_line = carryLine,
            .open_paired = openPaired,
            .carry_remote = carryRemote,
            .clock_ms = clockMs,
            .post_json = postJson,
            .answer_json = answerJson,
        };
    }

    fn poll(ctx: *anyopaque, into: [*]u8, capacity: usize, written: *usize) callconv(.c) u32 {
        const self: *StubHost = @ptrCast(@alignCast(ctx));
        if (self.events.items.len == 0) {
            written.* = 0;
            return @backingInt(host_mod.HostEventKind.empty);
        }
        const event = self.events.items[0];
        if (event.bytes.len > capacity) {
            written.* = event.bytes.len;
            return @backingInt(event.kind);
        }
        const ev = self.events.orderedRemove(0);
        defer self.gpa.free(ev.bytes);
        @memcpy(into[0..ev.bytes.len], ev.bytes);
        written.* = ev.bytes.len;
        return @backingInt(ev.kind);
    }

    fn tell(ctx: *anyopaque, event: u32, arg: u32) callconv(.c) void {
        const self: *StubHost = @ptrCast(@alignCast(ctx));
        self.tells.append(self.gpa, .{ .event = event, .arg = arg }) catch {};
    }

    fn carryLine(ctx: *anyopaque, line_ptr: [*]const u8, line_len: usize) callconv(.c) void {
        const self: *StubHost = @ptrCast(@alignCast(ctx));
        const owned = self.gpa.dupe(u8, line_ptr[0..line_len]) catch return;
        self.lines.append(self.gpa, owned) catch self.gpa.free(owned);
    }

    fn openPaired(ctx: *anyopaque, url_ptr: [*]const u8, url_len: usize) callconv(.c) i32 {
        _ = url_ptr;
        _ = url_len;
        const self: *StubHost = @ptrCast(@alignCast(ctx));
        self.opened += 1;
        return 0;
    }

    fn carryRemote(ctx: *anyopaque, io: *host_mod.BufIo) callconv(.c) i32 {
        _ = ctx;
        io.out_written.* = 0;
        return 0;
    }

    fn clockMs(ctx: *anyopaque, out: *u64) callconv(.c) i32 {
        _ = ctx;
        out.* = 0;
        return 0;
    }

    fn postJson(ctx: *anyopaque, json_ptr: [*]const u8, json_len: usize) callconv(.c) i32 {
        _ = ctx;
        _ = json_ptr;
        _ = json_len;
        return 0;
    }

    fn answerJson(ctx: *anyopaque, io: *host_mod.BufIo) callconv(.c) i32 {
        _ = ctx;
        io.out_written.* = 0;
        return 0;
    }
};

test "dry city ui drains host face entries and handles quiet keys via host" {
    const gpa = std.testing.allocator;
    var stub: StubHost = .{ .gpa = gpa };
    defer stub.deinit();
    try stub.pushFace(.quiet_host);
    try stub.pushEntries(&.{"projected note"});
    try stub.pushNotice("pairing soon");

    const url = "http://127.0.0.1:3425/";
    const city = "demo";
    const config = host_mod.CityConfig{
        .url_ptr = url.ptr,
        .url_len = url.len,
        .city_ptr = city.ptr,
        .city_len = city.len,
        .token_ptr = null,
        .token_len = 0,
        .surface = 1,
    };
    var host = stub.asHost();
    const code = run(gpa, &config, &host, .dry);
    try std.testing.expectEqual(@as(i32, 0), code);

    var ui: Ui = undefined;
    try ui.init(gpa, &config, &host);
    defer ui.deinit();
    ui.dry = true;
    ui.shown = .quiet_host;
    ui.onKey(.{ .code = .esc });
    ui.onKey(.{ .code = .enter });
    try std.testing.expect(stub.tells.items.len >= 1);
    try std.testing.expectEqual(@backingInt(host_mod.LifecycleEvent.back), stub.tells.items[0].event);
    try std.testing.expectEqual(@as(usize, 1), stub.opened);
}

test "cli enter forwards the line to the host" {
    const gpa = std.testing.allocator;
    var stub: StubHost = .{ .gpa = gpa };
    defer stub.deinit();
    const url = "http://127.0.0.1:1/";
    const city = "c";
    const config = host_mod.CityConfig{
        .url_ptr = url.ptr,
        .url_len = url.len,
        .city_ptr = city.ptr,
        .city_len = city.len,
        .token_ptr = null,
        .token_len = 0,
        .surface = 0,
    };
    var host = stub.asHost();
    var ui: Ui = undefined;
    try ui.init(gpa, &config, &host);
    defer ui.deinit();
    ui.dry = true;
    ui.shown = .cli;
    try ui.editor.set("/serving");
    ui.enter();
    try std.testing.expectEqual(@as(usize, 1), stub.lines.items.len);
    try std.testing.expectEqualStrings("/serving", stub.lines.items[0]);
}

test "cli escape dismisses the menu then the draft then requests the room stop" {
    const gpa = std.testing.allocator;
    var stub: StubHost = .{ .gpa = gpa };
    defer stub.deinit();
    const url = "http://127.0.0.1:1/";
    const city = "c";
    const config = host_mod.CityConfig{
        .url_ptr = url.ptr,
        .url_len = url.len,
        .city_ptr = city.ptr,
        .city_len = city.len,
        .token_ptr = null,
        .token_len = 0,
        .surface = 0,
    };
    var host = stub.asHost();
    var ui: Ui = undefined;
    try ui.init(gpa, &config, &host);
    defer ui.deinit();
    ui.dry = true;
    ui.shown = .cli;
    try ui.editor.set("/w");
    ui.onKey(.{ .code = .tab });
    try std.testing.expect(ui.menu != null);

    ui.onKey(.{ .code = .esc });
    try std.testing.expect(ui.menu == null);
    try std.testing.expect(!ui.editor.isEmpty());
    ui.onKey(.{ .code = .esc });
    try std.testing.expect(ui.editor.isEmpty());
    try std.testing.expectEqual(@as(usize, 0), stub.lines.items.len);

    ui.onKey(.{ .code = .esc });
    try std.testing.expectEqual(@as(usize, 1), stub.lines.items.len);
    try std.testing.expectEqualStrings("/stop", stub.lines.items[0]);
    try std.testing.expectEqual(@as(usize, 0), stub.tells.items.len);
}

test "host asking event arms quit confirm and enter drains" {
    const gpa = std.testing.allocator;
    var stub: StubHost = .{ .gpa = gpa };
    defer stub.deinit();
    try stub.pushAsking(3);
    const url = "http://127.0.0.1:1/";
    const city = "c";
    const config = host_mod.CityConfig{
        .url_ptr = url.ptr,
        .url_len = url.len,
        .city_ptr = city.ptr,
        .city_len = city.len,
        .token_ptr = null,
        .token_len = 0,
        .surface = 0,
    };
    var host = stub.asHost();
    var ui: Ui = undefined;
    try ui.init(gpa, &config, &host);
    defer ui.deinit();
    ui.dry = true;
    ui.shown = .cli;
    ui.drainHost();
    try std.testing.expectEqual(@as(?u64, 3), ui.asking);
    ui.onKey(.{ .code = .enter });
    try std.testing.expect(ui.asking == null);
    try std.testing.expectEqual(@as(usize, 1), stub.tells.items.len);
    try std.testing.expectEqual(@backingInt(host_mod.LifecycleEvent.quit_drain), stub.tells.items[0].event);
}

test "the quiet host reveals only for the current hold and always accepts Enter" {
    const gpa = std.testing.allocator;
    var stub: StubHost = .{ .gpa = gpa };
    defer stub.deinit();
    const url = "http://127.0.0.1:3425/";
    const config: host_mod.CityConfig = .{
        .url_ptr = url.ptr,
        .url_len = url.len,
        .city_ptr = "demo",
        .city_len = 4,
        .token_ptr = null,
        .token_len = 0,
        .surface = 1,
    };
    const host = stub.asHost();
    var ui: Ui = undefined;
    try ui.init(gpa, &config, &host);
    defer ui.deinit();
    ui.dry = true;
    ui.turnTo(.quiet_host);

    try feed(&ui, "c");
    try feed(&ui, "\x07");
    try std.testing.expectEqual(@as(usize, 0), stub.tells.items.len);
    try feed(&ui, "\x1b[?15u");
    try feed(&ui, "\x1b[1087::103;5u");
    try feed(&ui, "\x1b[1087::103;5:2u");
    try std.testing.expectEqual(@as(usize, 1), stub.tells.items.len);
    const first = stub.tells.items[0];
    try std.testing.expectEqual(@backingInt(host_mod.LifecycleEvent.pair_code), first.event);
    try feed(&ui, "\x1b[1087::103;5:3u");
    try feed(&ui, "\x1b[103;5u");
    const second = stub.tells.items[1];
    const code = "0123456789abcdef0123456789abcdef";
    try stub.pushPairing(first.arg, 0, code);
    ui.drainHost();
    try std.testing.expect(ui.pairing == .pending);
    try stub.pushPairing(second.arg, 0, code);
    ui.drainHost();
    try std.testing.expectEqualStrings(code, &ui.pairing.visible);
    try feed(&ui, "\x1b[120;5:3u");
    try feed(&ui, "\x1b[57442;5:3u");
    try std.testing.expect(ui.pairing == .visible);
    try feed(&ui, "\x1b[13;5u");
    try std.testing.expectEqual(@as(usize, 1), stub.opened);
    try feed(&ui, "\x1b[57448;1:3u");
    try std.testing.expect(ui.pairing == .idle);
    try feed(&ui, "\x1b[103;5:2u");
    try std.testing.expectEqual(@as(usize, 2), stub.tells.items.len);

    try feed(&ui, "\x1b[103;5u");
    try stub.pushPairing(stub.tells.items[2].arg, 1, "Could not issue a pairing code");
    ui.drainHost();
    try std.testing.expect(ui.pairing == .failed);
    try std.testing.expectEqualStrings("Could not issue a pairing code", ui.pairing_feedback.?.text);
    ui.pairing_feedback.?.expires = 0;
    ui.expirePairingFeedback();
    try std.testing.expect(ui.pairing_feedback == null);
    try feed(&ui, "\x1b[O");
    try std.testing.expect(ui.pairing == .idle);
}

fn feed(ui: *Ui, bytes: []const u8) !void {
    var used: usize = 0;
    const event = termio.parseOne(bytes, &used) orelse return error.InvalidTestEvent;
    try std.testing.expectEqual(bytes.len, used);
    _ = ui.handleEvent(event);
}

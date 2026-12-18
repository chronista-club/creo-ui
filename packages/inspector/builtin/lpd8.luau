--!strict
-- Creo Inspector Built-in MIDI Luau Script: AKAI LPD8 mk2 (8 RGB Pads + 8 Q-Link Knobs)
-- Action: mem_1Ci6sZzM7RkmacKCTiUMgM
--
-- Customize & hot-reload without restarting by copying to `~/.config/creo/midi/lpd8.luau`.
-- Hardware mapping:
--   Q-Link Knobs 1..8: CC 70..77 (LPD8 mk2 factory Program 1) or CC 1..8 -> `act:set_editor_knob(slot, val / 127)`
--   RGB Pads     1..8: NoteOn 36..43 (velocity > 0)                      -> `act:set_editor_slot_touch(slot, vel / 127, true)` + `act:press_editor_slot_button(slot)`
--   Pad Release  1..8: NoteOff 36..43 (or NoteOn vel == 0)               -> `act:set_editor_slot_touch(slot, 0.0, false)`
--   Pad Pressure 1..8: PolyAftertouch (0xA0) / Channel Aftertouch (0xD0) -> `act:set_editor_slot_touch(slot, pressure / 127, ...)`
--   Pad RGB LEDs 1..8: 56-byte SysEx `F0 47 7F 4C 06 00 30 <8 × 6B> F7` (full 24-bit RGB, 25%..100% pressure-modulated)

local PAD_NOTE_FIRST = 36
local PAD_NOTE_LAST = 43
local QLINK_DEFAULT_FIRST = 70
local QLINK_DEFAULT_LAST = 77
local QLINK_ALT_FIRST = 1
local QLINK_ALT_LAST = 8

local held_pads: { [number]: boolean } = {}

local function pack7_pair(byte_val: number): (number, number)
	local clamped = math.clamp(math.floor(byte_val + 0.5), 0, 255)
	local hi = math.floor(clamped / 128)
	local lo = clamped % 128
	return hi, lo
end

function on_midi(msg, _state, act)
	if msg.kind == "cc" then
		local cc = msg.cc
		local val = msg.value
		if cc == nil or val == nil then
			return
		end
		if cc >= QLINK_DEFAULT_FIRST and cc <= QLINK_DEFAULT_LAST then
			act:set_editor_knob(cc - QLINK_DEFAULT_FIRST + 1, val / 127)
			return
		end
		if cc >= QLINK_ALT_FIRST and cc <= QLINK_ALT_LAST then
			act:set_editor_knob(cc - QLINK_ALT_FIRST + 1, val / 127)
			return
		end
		return
	end

	if msg.kind == "note_on" then
		local note = msg.note
		local vel = msg.velocity or 0
		if note ~= nil and note >= PAD_NOTE_FIRST and note <= PAD_NOTE_LAST then
			local slot = note - PAD_NOTE_FIRST + 1
			if vel > 0 then
				held_pads[slot] = true
				act:set_editor_slot_touch(slot, vel / 127, true)
				act:press_editor_slot_button(slot)
			else
				held_pads[slot] = nil
				act:set_editor_slot_touch(slot, 0.0, false)
			end
		end
		return
	end

	if msg.kind == "note_off" then
		local note = msg.note
		if note ~= nil and note >= PAD_NOTE_FIRST and note <= PAD_NOTE_LAST then
			local slot = note - PAD_NOTE_FIRST + 1
			held_pads[slot] = nil
			act:set_editor_slot_touch(slot, 0.0, false)
		end
		return
	end

	if msg.kind == "poly_aftertouch" then
		local note = msg.note
		local pressure = msg.pressure or 0
		if note ~= nil and note >= PAD_NOTE_FIRST and note <= PAD_NOTE_LAST then
			local slot = note - PAD_NOTE_FIRST + 1
			local is_held = held_pads[slot] == true or pressure > 0
			act:set_editor_slot_touch(slot, pressure / 127, is_held)
		end
		return
	end

	if msg.kind == "aftertouch" then
		local pressure = msg.pressure or 0
		for slot = 1, 8 do
			if held_pads[slot] == true then
				act:set_editor_slot_touch(slot, pressure / 127, true)
			end
		end
		return
	end
end

function render_leds(state, out)
	local ed = state.editor
	local rgbs = if ed ~= nil and ed.slot_rgbs ~= nil then ed.slot_rgbs else {}
	local active = if ed ~= nil and ed.slot_active ~= nil then ed.slot_active else {}
	local touches = if ed ~= nil and ed.slot_touches ~= nil then ed.slot_touches else {}

	-- AKAI LPD8 mk2 bulk RGB pad LED command (56 bytes total):
	-- F0 47 7F 4C 06 00 30 <8 pads × 6 bytes (R_hi, R_lo, G_hi, G_lo, B_hi, B_lo)> F7
	-- Occupied slots illuminate even in Standby (`EditorMode::Off`) to match on-screen `LPD8 Rack`
	-- and active Q-Link / Pad tuning; continuous touch/aftertouch swells idle brightness (`25%..100%`).
	local sysex: { number } = { 0xF0, 0x47, 0x7F, 0x4C, 0x06, 0x00, 0x30 }
	for i = 1, 8 do
		local c = rgbs[i]
		local r = 0
		local g = 0
		local b = 0
		if c ~= nil then
			local cr = c[1] or 0
			local cg = c[2] or 0
			local cb = c[3] or 0
			if cr > 0 or cg > 0 or cb > 0 then
				local touch = math.clamp(touches[i] or 0, 0, 1)
				local gain = if active[i] == true then 1.0 else (0.25 + 0.75 * touch)
				r = cr * gain
				g = cg * gain
				b = cb * gain
			end
		end
		local r_hi, r_lo = pack7_pair(r)
		local g_hi, g_lo = pack7_pair(g)
		local b_hi, b_lo = pack7_pair(b)
		table.insert(sysex, r_hi)
		table.insert(sysex, r_lo)
		table.insert(sysex, g_hi)
		table.insert(sysex, g_lo)
		table.insert(sysex, b_hi)
		table.insert(sysex, b_lo)
	end
	table.insert(sysex, 0xF7)
	out:sysex(sysex)
end

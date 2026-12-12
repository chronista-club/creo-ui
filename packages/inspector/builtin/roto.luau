-- Builtin Melbourne Instruments ROTO-CONTROL (MIDI Mode · SETUP 10 "CREO") mapping for Creo Inspector.
-- Action: mem_1ChsNosTLfPnoePjUn4KnC
--
-- Customize & hot-reload without restarting by copying to `~/.config/creo/midi/roto.luau`!
-- Hardware setup (Channel 15, burned automatically via LNX `ApplyGearSetup` on slot 9 = SETUP 10):
--   Knobs   1..32 (4 hardware pages × 8): Channel 15, 14-bit CC (MSB = CC 0..31, LSB = CC 32..63, 0..16383)
--   Buttons 1..8  (repeated on 4 pages):  Channel 15, CC 64..71 (momentary push, 127=press / 0=release)

local CH = 15
local KNOB_MSB_FIRST = 0
local KNOB_MSB_LAST = 31
local KNOB_LSB_FIRST = 32
local KNOB_LSB_LAST = 63

local SW_BANK_PREV = 64
local SW_BANK_NEXT = 65
local SW_TAB_NEXT = 66
local SW_PICK = 67
local SW_EDITOR = 68
local SW_SURFACE = 69
local SW_RESET = 70
local SW_SEND = 71

local msb: { [number]: number } = {}
local pressed: { [number]: boolean } = {}

local function rising_edge(cc: number, value: number): boolean
    local down = value >= 64
    local was_down = pressed[cc] == true
    pressed[cc] = down
    return down and not was_down
end

function on_midi(msg, _state, act)
    if msg.kind ~= "cc" or msg.channel ~= CH then
        return
    end

    local cc = msg.cc
    if cc >= KNOB_MSB_FIRST and cc <= KNOB_MSB_LAST then
        local seat = cc - KNOB_MSB_FIRST + 1
        msb[seat] = msg.value
        return
    end

    if cc >= KNOB_LSB_FIRST and cc <= KNOB_LSB_LAST then
        local seat = cc - KNOB_LSB_FIRST + 1
        local hi = msb[seat]
        if hi ~= nil then
            local val14 = (hi * 128) + msg.value
            act:set_roto_knob(seat, val14 / 16383)
        end
        return
    end

    if cc == SW_BANK_PREV then
        if rising_edge(cc, msg.value) then
            act:step_editor_bank(-1)
        end
    elseif cc == SW_BANK_NEXT then
        if rising_edge(cc, msg.value) then
            act:step_editor_bank(1)
        end
    elseif cc == SW_TAB_NEXT then
        if rising_edge(cc, msg.value) then
            act:step_editor_tab(1)
        end
    elseif cc == SW_PICK then
        if rising_edge(cc, msg.value) then
            act:toggle_pick()
        end
    elseif cc == SW_EDITOR then
        if rising_edge(cc, msg.value) then
            act:toggle_editor()
        end
    elseif cc == SW_SURFACE then
        if rising_edge(cc, msg.value) then
            act:step_surface(1)
        end
    elseif cc == SW_RESET then
        if rising_edge(cc, msg.value) then
            act:reset_all()
        end
    elseif cc == SW_SEND then
        if rising_edge(cc, msg.value) then
            act:send_editor_review()
        end
    end
end

function render_leds(state, out)
    local ed = state.editor
    out:cc(CH, SW_BANK_PREV, if ed.has_prev_bank then 127 else 0)
    out:cc(CH, SW_BANK_NEXT, if ed.has_next_bank then 127 else 0)
    out:cc(CH, SW_TAB_NEXT, 0)
    out:cc(CH, SW_PICK, if ed.picking then 127 else 0)
    out:cc(CH, SW_EDITOR, if ed.open then 127 else 0)
    out:cc(CH, SW_SURFACE, 0)
    out:cc(CH, SW_RESET, 0)
    out:cc(CH, SW_SEND, if ed.change_count > 0 then 127 else 0)
end

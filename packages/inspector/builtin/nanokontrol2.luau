--!strict
-- Creo Inspector ビルトイン MIDI Luau スクリプト: KORG nanoKONTROL2（標準 CC Mode / Ch1）
-- ~/.config/creo/midi/nanokontrol2.luau（または ~/.config/vp/midi/nanokontrol2.luau）で上書き・無停止ホットリロード可能。

local held: { [number]: boolean } = {}

local function edge_press(cc: number, value: number): boolean
	local pressed = value >= 64
	if pressed and not held[cc] then
		held[cc] = true
		return true
	elseif not pressed then
		held[cc] = false
	end
	return false
end

function on_midi(msg, state, act)
	if msg.kind ~= "cc" or msg.channel ~= 1 then
		return
	end
	local cc = msg.cc
	local value = msg.value
	if cc == nil or value == nil then
		return
	end

	-- CYCLE (CC 46): 対象 Surface の Editor Mode ON / OFF トグル
	if cc == 46 then
		if edge_press(cc, value) then
			act:toggle_editor()
		end
		return
	end

	-- SET MARKER (CC 60): 「画面から選ぶ (Pick)」の遠隔トグル
	if cc == 60 then
		if edge_press(cc, value) then
			act:toggle_pick()
		end
		return
	end

	-- MARKER ◀ (CC 61) / MARKER ▶ (CC 62): タブ移動（全体 → 部品 → 変更・送信）
	if cc == 61 or cc == 62 then
		if edge_press(cc, value) then
			act:step_editor_tab(if cc == 61 then -1 else 1)
		end
		return
	end

	-- ◀◀ (CC 43) / ▶▶ (CC 44): ノブ 1〜8 のバンク移動（8 個ずつ）
	if cc == 43 or cc == 44 then
		if edge_press(cc, value) then
			act:step_editor_bank(if cc == 43 then -1 else 1)
		end
		return
	end

	-- RECORD (CC 45): 変更差分 + メモを Agent（VP wire / クリップボード）へ送信
	if cc == 45 then
		if edge_press(cc, value) then
			act:send_editor_review()
		end
		return
	end

	-- STOP (CC 42): 現在の Surface の変更を既定値へ一括リセット
	if cc == 42 then
		if edge_press(cc, value) then
			act:reset_all()
		end
		return
	end

	-- TRACK ◀ (CC 58) / TRACK ▶ (CC 59): 接続中の Surface（アプリ面）切り替え
	if cc == 58 or cc == 59 then
		if edge_press(cc, value) then
			act:step_surface(if cc == 58 then -1 else 1)
		end
		return
	end

	-- ノブ 1〜8 (CC 16..23): 現在のバンクのスロット 1〜8 を調整（Pickup 保護つき）
	if cc >= 16 and cc <= 23 then
		act:set_editor_knob(cc - 16 + 1, value / 127)
		return
	end
end

function render_leds(state, out)
	local editor = state.editor
	local open = editor ~= nil and editor.open
	local picking = editor ~= nil and editor.picking
	local has_changes = editor ~= nil and editor.change_count > 0

	-- CYCLE (CC 46): Editor Mode ON で点灯
	out:cc(1, 46, if open then 127 else 0)
	-- SET MARKER (CC 60): Picking 中に点灯
	out:cc(1, 60, if picking then 127 else 0)
	-- ◀◀ / ▶▶ (CC 43 / 44): 前後バンクが存在する時だけ点灯
	out:cc(1, 43, if open and editor.has_prev_bank then 127 else 0)
	out:cc(1, 44, if open and editor.has_next_bank then 127 else 0)
	-- RECORD (CC 45): 送信可能な変更差分がある時だけ点灯
	out:cc(1, 45, if has_changes then 127 else 0)

	-- S1〜S8 (CC 32..39): Pickup 捕捉済み（armed）のノブスロットを点灯
	local armed = if editor ~= nil and editor.armed_slots ~= nil then editor.armed_slots else {}
	for i = 1, 8 do
		out:cc(1, 31 + i, if armed[i] then 127 else 0)
	end
end

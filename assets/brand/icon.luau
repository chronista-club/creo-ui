-- Creo UI Motion ID (.vp.kdl icon)
-- 共通 UI（Web / Apple / Rust）を貫く 4 つの基本オブジェクト
-- （Token Block / Rotary Dial / Slider / Platform Layers）が
-- 単一の 2x2 グリッドに精密整列し、稼働中は同じリズムで同期する。
--
-- VP sandbox 制約: base + math のみ（string / table 標準ライブラリ不使用）

local PI = math.pi
local TAU = PI * 2.0

local function clamp(v, lo, hi)
	if v < lo then
		return lo
	end
	if v > hi then
		return hi
	end
	return v
end

return function(ctx)
	local out = {}
	local state = ctx.state or "idle"
	local active = ctx.active == true
	local is_dark = ctx.theme ~= "light"
	local rhythm = ctx.rhythm
	local has_beat = rhythm ~= nil and rhythm.active == true and state ~= "paused"
	local phase = has_beat and (rhythm.phase or 0.0) or 0.0
	local wave = has_beat and math.sin(phase * TAU) or 0.0
	local wave_q = has_beat and math.sin((phase + 0.25) * TAU) or 0.0
	local pulse = has_beat and (0.5 + 0.5 * math.cos(phase * TAU)) or 0.0

	-- Creo UI ブランドカラー（Mint 基調 + Sky サブ。needs_you / paused は意味色へ）
	local mint = is_dark and "#34D399" or "#059669"
	local sky = is_dark and "#38BDF8" or "#0284C7"
	local primary = mint
	local secondary = sky
	if state == "needs_you" then
		primary = "warning"
		secondary = "warning"
	elseif state == "paused" then
		primary = "muted"
		secondary = "muted"
	end

	local base_alpha = 0.88
	if active then
		base_alpha = 1.0
	elseif state == "paused" then
		base_alpha = 0.58
	end

	-- 0. 整列を感じさせる極細クロスヘアガイド（2x2 共通グリッドの基準線）
	local guide_alpha = active and 0.26 or 0.16
	if state == "working" and has_beat then
		guide_alpha = guide_alpha + 0.10 * pulse
	end
	out[#out + 1] = {
		kind = "line",
		x1 = 0.50,
		y1 = 0.12,
		x2 = 0.50,
		y2 = 0.88,
		stroke = "muted",
		width = 0.022,
		alpha = guide_alpha,
	}
	out[#out + 1] = {
		kind = "line",
		x1 = 0.12,
		y1 = 0.50,
		x2 = 0.88,
		y2 = 0.50,
		stroke = "muted",
		width = 0.022,
		alpha = guide_alpha,
	}

	-- 1. 左上: Token / Surface Block（基準グリッド角の正方形スウォッチ）
	local block_alpha = base_alpha
	if state == "needs_you" and has_beat then
		block_alpha = 0.65 + 0.35 * pulse
	end
	out[#out + 1] = {
		kind = "rect",
		x = 0.13,
		y = 0.13,
		w = 0.30,
		h = 0.30,
		fill = primary,
		alpha = block_alpha,
	}
	-- ブロック内の整列アクセントバー（UI カード・トークン見本のニュアンス）
	out[#out + 1] = {
		kind = "rect",
		x = 0.18,
		y = 0.19,
		w = 0.14,
		h = 0.048,
		fill = is_dark and "#0B1215" or "#FFFFFF",
		alpha = state == "paused" and 0.35 or 0.72,
	}

	-- 2. 右上: Rotary Dial / Knob（270度レンジ弧 + 静かな微呼吸）
	local dial_x = 0.72
	local dial_y = 0.28
	local dial_r = 0.142
	local dial_start = 0.75 * PI
	local dial_full = 1.50 * PI
	local dial_ratio = 0.68
	if state == "working" and has_beat then
		dial_ratio = clamp(0.68 + 0.035 * wave, 0.20, 0.96)
	elseif state == "needs_you" and has_beat then
		dial_ratio = 0.64 + 0.06 * pulse
	elseif state == "paused" then
		dial_ratio = 0.28
	end
	-- 背景トラック弧
	out[#out + 1] = {
		kind = "arc",
		x = dial_x,
		y = dial_y,
		r = dial_r,
		start = dial_start,
		sweep = dial_full,
		stroke = "tint",
		width = 0.062,
		alpha = 0.24 * base_alpha,
	}
	-- 値スウィープ弧
	out[#out + 1] = {
		kind = "arc",
		x = dial_x,
		y = dial_y,
		r = dial_r,
		start = dial_start,
		sweep = dial_full * dial_ratio,
		stroke = primary,
		width = 0.072,
		alpha = base_alpha,
	}
	-- 中心エンコーダ核
	out[#out + 1] = {
		kind = "circle",
		x = dial_x,
		y = dial_y,
		r = 0.040,
		fill = "tint",
		alpha = 0.85 * base_alpha,
	}

	-- 3. 左下: Horizontal Slider（共通トークンで微かに呼吸するスライダー）
	local sl_x0 = 0.13
	local sl_x1 = 0.43
	local sl_y = 0.72
	local sl_ratio = 0.62
	if state == "working" and has_beat then
		sl_ratio = clamp(0.62 + 0.04 * wave_q, 0.18, 0.88)
	elseif state == "needs_you" and has_beat then
		sl_ratio = 0.58 + 0.08 * pulse
	elseif state == "paused" then
		sl_ratio = 0.30
	end
	local thumb_x = sl_x0 + (sl_x1 - sl_x0) * sl_ratio
	-- トラック全体
	out[#out + 1] = {
		kind = "line",
		x1 = sl_x0,
		y1 = sl_y,
		x2 = sl_x1,
		y2 = sl_y,
		stroke = "tint",
		width = 0.056,
		alpha = 0.26 * base_alpha,
	}
	-- アクティブ塗りトラック
	out[#out + 1] = {
		kind = "line",
		x1 = sl_x0,
		y1 = sl_y,
		x2 = thumb_x,
		y2 = sl_y,
		stroke = secondary,
		width = 0.062,
		alpha = base_alpha,
	}
	-- スライダーツマミ
	out[#out + 1] = {
		kind = "circle",
		x = thumb_x,
		y = sl_y,
		r = 0.068,
		fill = "tint",
		stroke = secondary,
		width = 0.030,
		alpha = base_alpha,
	}

	-- 4. 右下: 3 Platform Token Bars（Web / Apple / Rust が同一グリッド端に整列）
	local bx = 0.57
	local bw_full = 0.30
	local bh = 0.058
	local bar1_w = bw_full
	local bar2_w = 0.21
	local bar3_w = 0.26
	if state == "working" and has_beat then
		bar1_w = clamp(bw_full - 0.010 + 0.010 * wave, 0.14, bw_full)
		bar2_w = clamp(0.21 + 0.010 * wave_q, 0.13, bw_full)
		bar3_w = clamp(0.26 - 0.010 * wave, 0.14, bw_full)
	end
	out[#out + 1] = {
		kind = "rect",
		x = bx,
		y = 0.575,
		w = bar1_w,
		h = bh,
		fill = primary,
		alpha = base_alpha,
	}
	out[#out + 1] = {
		kind = "rect",
		x = bx,
		y = 0.691,
		w = bar2_w,
		h = bh,
		fill = secondary,
		alpha = 0.92 * base_alpha,
	}
	out[#out + 1] = {
		kind = "rect",
		x = bx,
		y = 0.807,
		w = bar3_w,
		h = bh,
		fill = "tint",
		alpha = 0.72 * base_alpha,
	}

	return out
end

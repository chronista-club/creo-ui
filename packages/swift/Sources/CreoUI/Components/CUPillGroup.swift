import SwiftUI
#if canImport(AppKit) && !targetEnvironment(macCatalyst)
import AppKit
#endif

/// `CUPillGroup` の滑走背景ピルのトーン。
public enum CUPillGroupTone: String, CaseIterable, Sendable {
    /// ブランドカラー塗り＋微光彩＋反転テキスト（Creo Memories `topEdge` 既定）
    case brand
    /// 浮き上がったサーフェス塗り＋微細ボーダー（控えめなツールバー向け）
    case surface
}

/// `CUPillGroup` のサイズ階層。
public enum CUPillGroupSize: String, CaseIterable, Sendable {
    case s
    case m
    case l
}

/// `CUPillGroup` のラベル表示戦略。
public enum CUPillLabelDisplay: String, CaseIterable, Sendable {
    /// 選択中の項目のみラベルを展開し、アイコン付きの非選択項目はアイコン単体＋ツールチップに折りたたむ
    case activeOnly
    /// すべての項目で常にラベルを表示する
    case always
}

/// `CUPillGroup` に並べる個別ピル項目。
public struct CUPillItem<ID: Hashable>: Identifiable, Equatable {
    public let id: ID
    public let title: String
    /// CreoUI 共通アイコンカタログ（70 種）のアイコン
    public let icon: CreoIconName?
    /// SF Symbols 名（`icon` 未指定時に利用可能）
    public let systemImage: String?
    /// 末尾に添えるバッジ文字列（未読件数等）
    public let badge: String?
    /// ツールチップや VoiceOver 用の明示ラベル（省略時は `title`）
    public let accessibilityTitle: String?
    public let isDisabled: Bool

    public init(
        id: ID,
        title: String,
        icon: CreoIconName? = nil,
        systemImage: String? = nil,
        badge: String? = nil,
        accessibilityTitle: String? = nil,
        isDisabled: Bool = false
    ) {
        self.id = id
        self.title = title
        self.icon = icon
        self.systemImage = systemImage
        self.badge = badge
        self.accessibilityTitle = accessibilityTitle
        self.isDisabled = isDisabled
    }

    public var resolvedAccessibilityLabel: String {
        if let explicit = accessibilityTitle, !explicit.isEmpty {
            return explicit
        }
        return title
    }

    public var hasLeadingIcon: Bool {
        icon != nil || (systemImage.map { !$0.isEmpty } ?? false)
    }
}

/// `CUPillGroup` 内の 1 つのカプセルレール（複数レール間を単一ピルが横断滑走する）。
public struct CUPillGroupRail<ID: Hashable>: Identifiable, Equatable {
    public let id: String
    public let title: String?
    public let isSubtle: Bool
    public let items: [CUPillItem<ID>]

    public init(
        id: String,
        title: String? = nil,
        isSubtle: Bool = false,
        items: [CUPillItem<ID>]
    ) {
        self.id = id
        self.title = title
        self.isSubtle = isSubtle
        self.items = items
    }
}

/// `CUPillGroup` のサイズ別寸法（単体テスト・レイアウト検証用）。
public struct CUPillGroupMetrics: Equatable, Sendable {
    public let railHeight: CGFloat
    public let itemHeight: CGFloat
    public let railPadding: CGFloat
    public let expandedHorizontalPadding: CGFloat
    public let iconOnlyHorizontalPadding: CGFloat
    public let fontSize: CGFloat
    public let iconSize: CGFloat

    public static func forSize(_ size: CUPillGroupSize) -> CUPillGroupMetrics {
        switch size {
        case .s:
            return CUPillGroupMetrics(
                railHeight: 28,
                itemHeight: 20,
                railPadding: 3,
                expandedHorizontalPadding: 9,
                iconOnlyHorizontalPadding: 6.5,
                fontSize: 11,
                iconSize: 12.5
            )
        case .m:
            return CUPillGroupMetrics(
                railHeight: 32,
                itemHeight: 24,
                railPadding: 3,
                expandedHorizontalPadding: 11,
                iconOnlyHorizontalPadding: 8,
                fontSize: CreoUITokens.typographySizeXs,
                iconSize: 14
            )
        case .l:
            return CUPillGroupMetrics(
                railHeight: 38,
                itemHeight: 30,
                railPadding: 3,
                expandedHorizontalPadding: 14,
                iconOnlyHorizontalPadding: 10,
                fontSize: CreoUITokens.typographySizeS,
                iconSize: 15.5
            )
        }
    }
}

/// `CUPillGroup` の純粋タイミング・キーボード移動・WCAG コントラスト解決ロジック
/// （`creo-ui-rhythm` 外部依存ゼロ、`CreoUITokens.rhythmTempoBpm` 直結）。
public enum CUPillGroupBehavior {
    public static let glideDurationSeconds: Double = 0.28
    public static let glideExponent: Double = 3.4
    public static let inkFlipRatio: Double = 0.42
    public static let cursorDecayBeats: Double = 3.0

    public static var inkFlipDelaySeconds: Double {
        glideDurationSeconds * inkFlipRatio
    }

    /// 正規化された Synchro Glide イージング曲線 `1 - (1 - t)^3.4`（Web `easeOutPillGlide` / GPUI `ease_out_pill_glide` と同一）。
    public static func easeOutGlide(_ t: Double) -> Double {
        guard t.isFinite else { return 1.0 }
        let clamped = min(1.0, max(0.0, t))
        return 1.0 - pow(1.0 - clamped, glideExponent)
    }

    /// DTCG `rhythm.tempo.bpm`（既定 `82.7`）から一時フォーカスカーソル枠の 3 拍減衰秒数を算出する。
    public static func cursorDecayDuration(
        bpm: Double = CreoUITokens.rhythmTempoBpm,
        beats: Double = cursorDecayBeats
    ) -> Double {
        let safeBpm = (bpm.isFinite && bpm > 0) ? bpm : CreoUITokens.rhythmTempoBpm
        let safeBeats = (beats.isFinite && beats > 0) ? beats : cursorDecayBeats
        return (safeBeats * 60.0) / safeBpm
    }

    /// 複数レールを横断して次の有効項目 ID を返す（すべて無効または空なら `nil`）。
    public static func nextEnabledID<ID: Hashable>(
        in rails: [CUPillGroupRail<ID>],
        from current: ID?,
        delta: Int
    ) -> ID? {
        guard delta != 0 else { return current }
        let enabled = rails.flatMap(\.items).filter { !$0.isDisabled }.map(\.id)
        guard !enabled.isEmpty else { return nil }
        guard let current, let idx = enabled.firstIndex(of: current) else {
            return delta > 0 ? enabled.first : enabled.last
        }
        let step = delta > 0 ? 1 : enabled.count - 1
        return enabled[(idx + step) % enabled.count]
    }

    /// クリック時の次状態を決定する（`allowsDeselection == true` で同一項目再タップ時は `nil`）。
    public static func toggledSelection<ID: Hashable>(
        tapped: ID,
        current: ID?,
        allowsDeselection: Bool
    ) -> ID? {
        if current == tapped {
            return allowsDeselection ? nil : current
        }
        return tapped
    }

    /// `Color.Resolved` の線形 RGB から WCAG 相対輝度を算出する。
    public static func relativeLuminance(of resolved: Color.Resolved) -> Double {
        let r = min(1.0, max(0.0, Double(resolved.linearRed)))
        let g = min(1.0, max(0.0, Double(resolved.linearGreen)))
        let b = min(1.0, max(0.0, Double(resolved.linearBlue)))
        return 0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// 2 つの `Color.Resolved` 間の WCAG コントラスト比 (`1.0...21.0`) を返す。
    public static func contrastRatio(_ a: Color.Resolved, _ b: Color.Resolved) -> Double {
        let l1 = relativeLuminance(of: a)
        let l2 = relativeLuminance(of: b)
        return (max(l1, l2) + 0.05) / (min(l1, l2) + 0.05)
    }

    /// 全 12 テーマ（パステル系の `.mintLight` / `.soraLight` 含む）で WCAG AA (`>= 4.5:1`) を満たす
    /// アクティブピル上の文字・アイコン色を解決する（Web `--on-fill-brand` / `--text-brand-readable` および GPUI `on_solid_fill` / `readable_brand_text` と対称）。
    public static func activeForegroundColor(
        tone: CUPillGroupTone,
        theme: CreoTheme,
        in environment: EnvironmentValues
    ) -> Color {
        switch tone {
        case .brand:
            let bg = theme.brandPrimary.resolve(in: environment)
            let candidates: [Color] = [
                theme.surfaceBgBase,
                theme.textPrimary,
                theme.textInverse,
                .black,
                .white,
            ]
            var bestColor = theme.surfaceBgBase
            var bestRatio = -1.0
            for candidate in candidates {
                let ratio = contrastRatio(candidate.resolve(in: environment), bg)
                if ratio > bestRatio {
                    bestRatio = ratio
                    bestColor = candidate
                }
            }
            return bestColor

        case .surface:
            let bg = theme.surfaceSurface.resolve(in: environment)
            if contrastRatio(theme.brandPrimary.resolve(in: environment), bg) >= 4.5 {
                return theme.brandPrimary
            }
            if contrastRatio(theme.brandPrimaryActive.resolve(in: environment), bg) >= 4.5 {
                return theme.brandPrimaryActive
            }
            let primaryRatio = contrastRatio(theme.textPrimary.resolve(in: environment), bg)
            let inverseRatio = contrastRatio(theme.textInverse.resolve(in: environment), bg)
            return primaryRatio >= inverseRatio ? theme.textPrimary : theme.textInverse
        }
    }

    /// Determines whether a `Button` action should arm/re-trigger the 3-beat temporary focus cursor ring
    /// (`true` for keyboard `Space`/`Return` or remote select) vs suppress/clear it (`false` for pointer/touch tap).
    public static func shouldArmCursorOnButtonAction(
        isPointerEvent: Bool,
        isItemFocused: Bool,
        isFocusOnlyPlatform: Bool
    ) -> Bool {
        if isPointerEvent {
            return false
        }
        if isFocusOnlyPlatform {
            return true
        }
        return isItemFocused
    }

    #if canImport(AppKit) && !targetEnvironment(macCatalyst)
    static func isCurrentAppKitEventPointer() -> Bool {
        guard let event = NSApp?.currentEvent else { return false }
        switch event.type {
        case .leftMouseDown, .leftMouseUp, .leftMouseDragged,
             .rightMouseDown, .rightMouseUp, .rightMouseDragged,
             .otherMouseDown, .otherMouseUp, .otherMouseDragged,
             .pressure, .gesture, .directTouch:
            return true
        default:
            return false
        }
    }
    #endif
}

private struct CUPillSynchroGlideAnimation: CustomAnimation {
    let duration: TimeInterval

    func animate<V: VectorArithmetic>(value: V, time: TimeInterval, context: inout AnimationContext<V>) -> V? {
        guard duration > 0, time < duration else { return nil }
        let progress = CUPillGroupBehavior.easeOutGlide(time / duration)
        return value.scaled(by: progress)
    }

    func shouldMerge<V: VectorArithmetic>(
        previous: Animation,
        value: V,
        time: TimeInterval,
        context: inout AnimationContext<V>
    ) -> Bool {
        false
    }
}

/// 複数レール横断で単一背景ピルが滑走（Synchro Glide + 42% インク反転）し、選択ラベル展開と
/// Rhythm 3 拍（`CreoUITokens.rhythmTempoBpm` 基準）で自然減衰する一時フォーカスカーソル枠を備えた標準ボタングループ。
public struct CUPillGroup<ID: Hashable>: View {
    private let rails: [CUPillGroupRail<ID>]
    private let activeID: ID?
    private let tone: CUPillGroupTone
    private let size: CUPillGroupSize
    private let labelDisplay: CUPillLabelDisplay
    private let allowsDeselection: Bool
    private let tempoBpm: Double
    private let onSelect: (ID?) -> Void

    @Namespace private var pillNamespace
    @Environment(\.self) private var environment
    @Environment(\.creoTheme) private var theme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @FocusState private var focusedID: ID?

    @State private var inkActiveID: ID?
    @State private var inkFlipTask: Task<Void, Never>?
    @State private var cursorRingID: ID?
    @State private var cursorRingOpacity: Double = 0
    @State private var cursorDecayTask: Task<Void, Never>?
    @State private var programmaticFocusTarget: ID?

    /// 複数レール構成のイニシャライザ。
    public init(
        rails: [CUPillGroupRail<ID>],
        activeID: ID?,
        tone: CUPillGroupTone = .brand,
        size: CUPillGroupSize = .m,
        labelDisplay: CUPillLabelDisplay = .activeOnly,
        allowsDeselection: Bool = false,
        tempoBpm: Double = CreoUITokens.rhythmTempoBpm,
        onSelect: @escaping (ID?) -> Void
    ) {
        self.rails = rails
        self.activeID = activeID
        self.tone = tone
        self.size = size
        self.labelDisplay = labelDisplay
        self.allowsDeselection = allowsDeselection
        self.tempoBpm = tempoBpm
        self.onSelect = onSelect
        self._inkActiveID = State(initialValue: activeID)
    }

    /// 単一レール構成の簡易イニシャライザ。
    public init(
        items: [CUPillItem<ID>],
        activeID: ID?,
        tone: CUPillGroupTone = .brand,
        size: CUPillGroupSize = .m,
        labelDisplay: CUPillLabelDisplay = .activeOnly,
        allowsDeselection: Bool = false,
        tempoBpm: Double = CreoUITokens.rhythmTempoBpm,
        onSelect: @escaping (ID?) -> Void
    ) {
        self.init(
            rails: [CUPillGroupRail(id: "primary", items: items)],
            activeID: activeID,
            tone: tone,
            size: size,
            labelDisplay: labelDisplay,
            allowsDeselection: allowsDeselection,
            tempoBpm: tempoBpm,
            onSelect: onSelect
        )
    }

    private var metrics: CUPillGroupMetrics {
        CUPillGroupMetrics.forSize(size)
    }

    private var glideAnimation: Animation? {
        guard !reduceMotion else { return nil }
        return Animation(CUPillSynchroGlideAnimation(duration: CUPillGroupBehavior.glideDurationSeconds))
    }

    public var body: some View {
        HStack(spacing: CreoUITokens.spacingS) {
            ForEach(rails) { rail in
                railView(rail)
            }
        }
        .animation(glideAnimation, value: activeID)
        .onAppear {
            inkActiveID = activeID
        }
        .onDisappear {
            inkFlipTask?.cancel()
            inkFlipTask = nil
            cursorDecayTask?.cancel()
            cursorDecayTask = nil
        }
        .onChange(of: activeID) { oldValue, newValue in
            inkFlipTask?.cancel()
            inkFlipTask = nil
            guard let newValue else {
                inkActiveID = nil
                return
            }
            let hadVisibleOld = oldValue.map { old in
                rails.contains { rail in rail.items.contains { $0.id == old } }
            } ?? false
            if reduceMotion || !hadVisibleOld {
                inkActiveID = newValue
                return
            }
            inkActiveID = nil
            let delayNs = UInt64(CUPillGroupBehavior.inkFlipDelaySeconds * 1_000_000_000)
            inkFlipTask = Task { @MainActor in
                try? await Task.sleep(nanoseconds: delayNs)
                guard !Task.isCancelled else { return }
                inkActiveID = newValue
            }
        }
        .onChange(of: reduceMotion) { _, isReduced in
            if isReduced {
                inkFlipTask?.cancel()
                inkFlipTask = nil
                inkActiveID = activeID
            }
        }
        .onChange(of: focusedID) { _, nextFocused in
            if let expected = programmaticFocusTarget, expected == nextFocused {
                programmaticFocusTarget = nil
                return
            }
            programmaticFocusTarget = nil
            #if canImport(AppKit) && !targetEnvironment(macCatalyst)
            if CUPillGroupBehavior.isCurrentAppKitEventPointer() {
                if nextFocused == nil {
                    clearTemporaryCursorRing()
                }
                return
            }
            #endif
            if let nextFocused {
                armTemporaryCursorRing(for: nextFocused)
            } else {
                clearTemporaryCursorRing()
            }
        }
        #if os(iOS) || os(macOS) || os(tvOS)
        .onKeyPress(phases: [.down, .repeat]) { press in
            switch press.key {
            case .leftArrow, .upArrow:
                return moveKeyboardSelection(delta: -1) ? .handled : .ignored
            case .rightArrow, .downArrow:
                return moveKeyboardSelection(delta: 1) ? .handled : .ignored
            case .home:
                return jumpToBoundarySelection(first: true) ? .handled : .ignored
            case .end:
                return jumpToBoundarySelection(first: false) ? .handled : .ignored
            default:
                return .ignored
            }
        }
        #endif
        #if os(macOS) || os(tvOS)
        .onMoveCommand { direction in
            switch direction {
            case .left, .up:
                _ = moveKeyboardSelection(delta: -1)
            case .right, .down:
                _ = moveKeyboardSelection(delta: 1)
            @unknown default:
                return
            }
        }
        #endif
    }

    private func moveKeyboardSelection(delta: Int) -> Bool {
        let anchor = focusedID ?? activeID
        guard let next = CUPillGroupBehavior.nextEnabledID(in: rails, from: anchor, delta: delta) else {
            return false
        }
        applyKeyboardTarget(next)
        return true
    }

    private func jumpToBoundarySelection(first: Bool) -> Bool {
        let enabled = rails.flatMap(\.items).filter { !$0.isDisabled }
        guard let next = (first ? enabled.first?.id : enabled.last?.id) else {
            return false
        }
        applyKeyboardTarget(next)
        return true
    }

    private func applyKeyboardTarget(_ next: ID) {
        programmaticFocusTarget = next
        focusedID = next
        armTemporaryCursorRing(for: next)
        if next != activeID {
            withAnimation(glideAnimation) {
                onSelect(next)
            }
        }
    }

    @ViewBuilder
    private func railView(_ rail: CUPillGroupRail<ID>) -> some View {
        let base = HStack(spacing: 2) {
            ForEach(rail.items) { item in
                pillButton(item)
            }
        }
        .padding(metrics.railPadding)
        .frame(height: metrics.railHeight)
        .background(
            Capsule()
                .fill(theme.surfaceBgSubtle.opacity(rail.isSubtle ? 0.64 : 0.88))
        )
        .overlay(
            Capsule()
                .strokeBorder(theme.surfaceBorder.opacity(0.75), lineWidth: 1)
        )
        .accessibilityElement(children: .contain)

        if let title = rail.title, !title.isEmpty {
            base.accessibilityLabel(title)
        } else {
            base
        }
    }

    @ViewBuilder
    private func pillButton(_ item: CUPillItem<ID>) -> some View {
        let isActive = item.id == activeID
        let hasActiveInk = item.id == inkActiveID
        let showLabel = !item.hasLeadingIcon || labelDisplay == .always || isActive
        let padX = showLabel ? metrics.expandedHorizontalPadding : metrics.iconOnlyHorizontalPadding
        let showCursor = cursorRingID == item.id && cursorRingOpacity > 0.001

        Button {
            guard !item.isDisabled else { return }
            #if canImport(AppKit) && !targetEnvironment(macCatalyst)
            let isPointer = CUPillGroupBehavior.isCurrentAppKitEventPointer()
            let isFocusOnly = false
            #elseif os(tvOS)
            let isPointer = false
            let isFocusOnly = true
            #else
            let isPointer = false
            let isFocusOnly = false
            #endif

            if CUPillGroupBehavior.shouldArmCursorOnButtonAction(
                isPointerEvent: isPointer,
                isItemFocused: focusedID == item.id,
                isFocusOnlyPlatform: isFocusOnly
            ) {
                armTemporaryCursorRing(for: item.id)
            } else {
                clearTemporaryCursorRing()
            }

            let next = CUPillGroupBehavior.toggledSelection(
                tapped: item.id,
                current: activeID,
                allowsDeselection: allowsDeselection
            )
            if next != activeID {
                withAnimation(glideAnimation) {
                    onSelect(next)
                }
            }
        } label: {
            HStack(spacing: showLabel && item.hasLeadingIcon ? 5 : 0) {
                if let creoIcon = item.icon {
                    CreoIcon(creoIcon, size: metrics.iconSize)
                } else if let sysName = item.systemImage, !sysName.isEmpty {
                    Image(systemName: sysName)
                        .font(.system(size: metrics.iconSize - 1, weight: isActive ? .semibold : .medium))
                }

                if showLabel {
                    Text(item.title)
                        .font(.system(size: metrics.fontSize, weight: isActive ? .semibold : .medium))
                        .lineLimit(1)
                        .fixedSize(horizontal: true, vertical: false)
                }

                if let badge = item.badge, !badge.isEmpty {
                    Text(badge)
                        .font(.system(size: max(10, metrics.fontSize - 1), weight: .semibold))
                        .padding(.leading, 4)
                }
            }
            .foregroundColor(foregroundColor(hasActiveInk: hasActiveInk))
            .padding(.horizontal, padX)
            .frame(height: metrics.itemHeight)
            .background {
                if isActive {
                    indicatorCapsule
                        .matchedGeometryEffect(id: "creo-pill-group-active-indicator", in: pillNamespace)
                }
            }
            .overlay {
                if showCursor {
                    Capsule()
                        .strokeBorder(theme.focusRingColor, lineWidth: 2)
                        .padding(-2)
                        .opacity(cursorRingOpacity)
                        .allowsHitTesting(false)
                }
            }
            .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .focused($focusedID, equals: item.id)
        .disabled(item.isDisabled)
        .opacity(item.isDisabled ? 0.45 : 1.0)
        .help(!showLabel ? item.resolvedAccessibilityLabel : "")
        .accessibilityLabel(item.resolvedAccessibilityLabel)
        .accessibilityAddTraits(isActive ? .isSelected : [])
    }

    @ViewBuilder
    private var indicatorCapsule: some View {
        switch tone {
        case .brand:
            Capsule()
                .fill(theme.brandPrimary)
                .shadow(color: theme.brandPrimary.opacity(0.36), radius: 5, y: 1)
        case .surface:
            Capsule()
                .fill(theme.surfaceSurface)
                .overlay(
                    Capsule()
                        .strokeBorder(theme.surfaceBorderSubtle, lineWidth: 1)
                )
                .shadow(color: theme.shadowBase.opacity(0.24), radius: 2, y: 1)
        }
    }

    private func foregroundColor(hasActiveInk: Bool) -> Color {
        guard hasActiveInk else { return theme.textSecondary }
        return CUPillGroupBehavior.activeForegroundColor(
            tone: tone,
            theme: theme,
            in: environment
        )
    }

    private func clearTemporaryCursorRing() {
        cursorDecayTask?.cancel()
        cursorDecayTask = nil
        cursorRingOpacity = 0
        cursorRingID = nil
    }

    private func armTemporaryCursorRing(for id: ID) {
        cursorDecayTask?.cancel()
        cursorRingID = id
        cursorRingOpacity = 1.0
        let totalSeconds = CUPillGroupBehavior.cursorDecayDuration(bpm: tempoBpm)

        if reduceMotion {
            cursorDecayTask = Task { @MainActor in
                try? await Task.sleep(nanoseconds: UInt64(totalSeconds * 1_000_000_000))
                guard !Task.isCancelled else { return }
                cursorRingOpacity = 0
                cursorRingID = nil
            }
            return
        }

        let holdSeconds = totalSeconds * 0.28
        let fadeSeconds = max(0.05, totalSeconds - holdSeconds)
        cursorDecayTask = Task { @MainActor in
            try? await Task.sleep(nanoseconds: UInt64(holdSeconds * 1_000_000_000))
            guard !Task.isCancelled else { return }
            withAnimation(.easeOut(duration: fadeSeconds)) {
                cursorRingOpacity = 0
            }
            try? await Task.sleep(nanoseconds: UInt64(fadeSeconds * 1_000_000_000))
            guard !Task.isCancelled else { return }
            cursorRingID = nil
        }
    }
}

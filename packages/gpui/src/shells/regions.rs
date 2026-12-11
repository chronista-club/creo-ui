//! Principal Layout region taxonomy matching Web `packages/core/src/shells/regions.ts`.
// Action: mem_1ChuBBU2A6R2bTqVVDvaYZ

/// Four perimeter edges surrounding `Region::Center` in `CreoEdgeShell`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EdgeRegion {
    LeftEdge,
    RightEdge,
    UpEdge,
    DownEdge,
}

impl EdgeRegion {
    pub const ALL: &'static [Self] = &[
        Self::LeftEdge,
        Self::RightEdge,
        Self::UpEdge,
        Self::DownEdge,
    ];

    /// Stable Web-compatible `data-region` identifier (`leftEdge`, `rightEdge`, `upEdge`, `downEdge`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LeftEdge => "leftEdge",
            Self::RightEdge => "rightEdge",
            Self::UpEdge => "upEdge",
            Self::DownEdge => "downEdge",
        }
    }
}

/// Product of two adjacent `EdgeRegion`s (`cornerTL`, `cornerTR`, `cornerBL`, `cornerBR`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CornerRegion {
    CornerTl,
    CornerTr,
    CornerBl,
    CornerBr,
}

impl CornerRegion {
    pub const ALL: &'static [Self] = &[
        Self::CornerTl,
        Self::CornerTr,
        Self::CornerBl,
        Self::CornerBr,
    ];

    /// Stable Web-compatible `data-region` identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CornerTl => "cornerTL",
            Self::CornerTr => "cornerTR",
            Self::CornerBl => "cornerBL",
            Self::CornerBr => "cornerBR",
        }
    }
}

/// Complete Principal Layout region set (`EdgeRegion | CornerRegion | Center`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    Center,
    LeftEdge,
    RightEdge,
    UpEdge,
    DownEdge,
    CornerTl,
    CornerTr,
    CornerBl,
    CornerBr,
}

impl Region {
    pub const ALL: &'static [Self] = &[
        Self::Center,
        Self::LeftEdge,
        Self::RightEdge,
        Self::UpEdge,
        Self::DownEdge,
        Self::CornerTl,
        Self::CornerTr,
        Self::CornerBl,
        Self::CornerBr,
    ];

    /// Stable Web-compatible `data-region` identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Center => "center",
            Self::LeftEdge => "leftEdge",
            Self::RightEdge => "rightEdge",
            Self::UpEdge => "upEdge",
            Self::DownEdge => "downEdge",
            Self::CornerTl => "cornerTL",
            Self::CornerTr => "cornerTR",
            Self::CornerBl => "cornerBL",
            Self::CornerBr => "cornerBR",
        }
    }

    #[must_use]
    pub const fn as_edge(self) -> Option<EdgeRegion> {
        match self {
            Self::LeftEdge => Some(EdgeRegion::LeftEdge),
            Self::RightEdge => Some(EdgeRegion::RightEdge),
            Self::UpEdge => Some(EdgeRegion::UpEdge),
            Self::DownEdge => Some(EdgeRegion::DownEdge),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_corner(self) -> Option<CornerRegion> {
        match self {
            Self::CornerTl => Some(CornerRegion::CornerTl),
            Self::CornerTr => Some(CornerRegion::CornerTr),
            Self::CornerBl => Some(CornerRegion::CornerBl),
            Self::CornerBr => Some(CornerRegion::CornerBr),
            _ => None,
        }
    }

    #[must_use]
    pub const fn is_edge(self) -> bool {
        self.as_edge().is_some()
    }

    #[must_use]
    pub const fn is_corner(self) -> bool {
        self.as_corner().is_some()
    }
}

impl From<EdgeRegion> for Region {
    fn from(edge: EdgeRegion) -> Self {
        match edge {
            EdgeRegion::LeftEdge => Self::LeftEdge,
            EdgeRegion::RightEdge => Self::RightEdge,
            EdgeRegion::UpEdge => Self::UpEdge,
            EdgeRegion::DownEdge => Self::DownEdge,
        }
    }
}

impl From<CornerRegion> for Region {
    fn from(corner: CornerRegion) -> Self {
        match corner {
            CornerRegion::CornerTl => Self::CornerTl,
            CornerRegion::CornerTr => Self::CornerTr,
            CornerRegion::CornerBl => Self::CornerBl,
            CornerRegion::CornerBr => Self::CornerBr,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_identifiers_match_web_principal_layout_taxonomy() {
        assert_eq!(EdgeRegion::ALL.len(), 4);
        assert_eq!(CornerRegion::ALL.len(), 4);
        assert_eq!(Region::ALL.len(), 9);

        assert_eq!(Region::Center.as_str(), "center");
        assert!(!Region::Center.is_edge());
        assert!(!Region::Center.is_corner());

        for &edge in EdgeRegion::ALL {
            let region = Region::from(edge);
            assert_eq!(region.as_str(), edge.as_str());
            assert_eq!(region.as_edge(), Some(edge));
            assert!(region.is_edge());
            assert!(!region.is_corner());
        }

        for &corner in CornerRegion::ALL {
            let region = Region::from(corner);
            assert_eq!(region.as_str(), corner.as_str());
            assert_eq!(region.as_corner(), Some(corner));
            assert!(region.is_corner());
            assert!(!region.is_edge());
        }
    }
}

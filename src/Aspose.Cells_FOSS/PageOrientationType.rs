use super::PageOrientation;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
/// Specifies page orientation type.
pub enum PageOrientationType {
    #[default]
    Default,
    Portrait,
    Landscape,
}

impl From<PageOrientation> for PageOrientationType {
    fn from(value: PageOrientation) -> Self {
        match value {
            PageOrientation::Default => Self::Default,
            PageOrientation::Portrait => Self::Portrait,
            PageOrientation::Landscape => Self::Landscape,
        }
    }
}

impl From<PageOrientationType> for PageOrientation {
    fn from(value: PageOrientationType) -> Self {
        match value {
            PageOrientationType::Default => Self::Default,
            PageOrientationType::Portrait => Self::Portrait,
            PageOrientationType::Landscape => Self::Landscape,
        }
    }
}

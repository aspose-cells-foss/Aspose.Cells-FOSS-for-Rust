use super::BorderLineStyle;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
/// Specifies border style type.
pub enum BorderStyleType {
    #[default]
    None,
    Thin,
    Medium,
    Thick,
    Dotted,
    Dashed,
    Double,
    Hair,
    MediumDashed,
    DashDot,
    MediumDashDot,
    DashDotDot,
    MediumDashDotDot,
    SlantedDashDot,
}

impl From<BorderStyleType> for BorderLineStyle {
    fn from(value: BorderStyleType) -> Self {
        match value {
            BorderStyleType::None => BorderLineStyle::None,
            BorderStyleType::Thin => BorderLineStyle::Thin,
            BorderStyleType::Medium => BorderLineStyle::Medium,
            BorderStyleType::Thick => BorderLineStyle::Thick,
            BorderStyleType::Dotted => BorderLineStyle::Dotted,
            BorderStyleType::Dashed => BorderLineStyle::Dashed,
            BorderStyleType::Double => BorderLineStyle::Double,
            BorderStyleType::Hair => BorderLineStyle::Hair,
            BorderStyleType::MediumDashed => BorderLineStyle::MediumDashed,
            BorderStyleType::DashDot => BorderLineStyle::DashDot,
            BorderStyleType::MediumDashDot => BorderLineStyle::MediumDashDot,
            BorderStyleType::DashDotDot => BorderLineStyle::DashDotDot,
            BorderStyleType::MediumDashDotDot => BorderLineStyle::MediumDashDotDot,
            BorderStyleType::SlantedDashDot => BorderLineStyle::SlantedDashDot,
        }
    }
}

impl From<BorderLineStyle> for BorderStyleType {
    fn from(value: BorderLineStyle) -> Self {
        match value {
            BorderLineStyle::None => BorderStyleType::None,
            BorderLineStyle::Thin => BorderStyleType::Thin,
            BorderLineStyle::Medium => BorderStyleType::Medium,
            BorderLineStyle::Thick => BorderStyleType::Thick,
            BorderLineStyle::Dotted => BorderStyleType::Dotted,
            BorderLineStyle::Dashed => BorderStyleType::Dashed,
            BorderLineStyle::Double => BorderStyleType::Double,
            BorderLineStyle::Hair => BorderStyleType::Hair,
            BorderLineStyle::MediumDashed => BorderStyleType::MediumDashed,
            BorderLineStyle::DashDot => BorderStyleType::DashDot,
            BorderLineStyle::MediumDashDot => BorderStyleType::MediumDashDot,
            BorderLineStyle::DashDotDot => BorderStyleType::DashDotDot,
            BorderLineStyle::MediumDashDotDot => BorderStyleType::MediumDashDotDot,
            BorderLineStyle::SlantedDashDot => BorderStyleType::SlantedDashDot,
        }
    }
}

#![forbid(unsafe_code)]
//! SigmaOS Seaborn integration: statistical chart configuration management.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SeabornError {
    #[error("plot not found: {0}")]
    PlotNotFound(String),
    #[error("invalid palette: {0}")]
    InvalidPalette(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SeabornPlotType {
    Heatmap,
    Pairplot,
    Violinplot,
    Boxplot,
    Regplot,
    Stripplot,
    Clustermap,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeabornTheme {
    pub style: String,
    pub palette: String,
    pub font_scale: f32,
}
impl SeabornTheme {
    pub fn new(style: &str, palette: &str) -> Result<Self, SeabornError> {
        let valid = [
            "deep",
            "muted",
            "pastel",
            "bright",
            "dark",
            "colorblind",
            "Blues",
            "Reds",
            "viridis",
            "husl",
            "Set2",
        ];
        if !valid.iter().any(|p| *p == palette) {
            return Err(SeabornError::InvalidPalette(format!(
                "unknown palette: {}",
                palette
            )));
        }
        Ok(Self {
            style: style.into(),
            palette: palette.into(),
            font_scale: 1.0,
        })
    }
    pub fn with_font_scale(mut self, s: f32) -> Self {
        self.font_scale = s;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeabornPlot {
    pub id: String,
    pub plot_type: SeabornPlotType,
    pub dataset: String,
    pub theme: Option<SeabornTheme>,
}
impl SeabornPlot {
    pub fn new(id: &str, plot_type: SeabornPlotType, dataset: &str) -> Self {
        Self {
            id: id.into(),
            plot_type,
            dataset: dataset.into(),
            theme: None,
        }
    }
    pub fn with_theme(mut self, t: SeabornTheme) -> Self {
        self.theme = Some(t);
        self
    }
}

pub struct SeabornManager {
    plots: Vec<SeabornPlot>,
}
impl SeabornManager {
    pub fn new() -> Self {
        Self { plots: vec![] }
    }
    pub fn add_plot(&mut self, p: SeabornPlot) {
        self.plots.push(p);
    }
    pub fn get_plot(&self, id: &str) -> Result<&SeabornPlot, SeabornError> {
        self.plots
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| SeabornError::PlotNotFound(id.into()))
    }
    pub fn themed_plots(&self) -> Vec<&SeabornPlot> {
        self.plots.iter().filter(|p| p.theme.is_some()).collect()
    }
}
impl Default for SeabornManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_plot_with_theme_aaa() {
        // Arrange
        let mut mgr = SeabornManager::new();
        let theme = SeabornTheme::new("whitegrid", "viridis")
            .unwrap()
            .with_font_scale(1.2);
        let p = SeabornPlot::new("p1", SeabornPlotType::Heatmap, "data/corr.csv").with_theme(theme);
        // Act
        mgr.add_plot(p);
        // Assert
        assert!(mgr.get_plot("p1").unwrap().theme.is_some());
        assert_eq!(mgr.themed_plots().len(), 1);
    }
    #[test]
    fn test_pairplot_aaa() {
        // Arrange
        let mut mgr = SeabornManager::new();
        mgr.add_plot(SeabornPlot::new(
            "p2",
            SeabornPlotType::Pairplot,
            "iris.csv",
        ));
        // Act
        let p = mgr.get_plot("p2").unwrap();
        // Assert
        assert_eq!(p.plot_type, SeabornPlotType::Pairplot);
    }
    #[test]
    fn test_invalid_palette_aaa() {
        // Arrange / Act
        let result = SeabornTheme::new("whitegrid", "invalid_palette_xyz");
        // Assert
        assert!(matches!(result, Err(SeabornError::InvalidPalette(_))));
    }
    #[test]
    fn test_plot_not_found_aaa() {
        // Arrange
        let mgr = SeabornManager::new();
        // Act / Assert
        assert!(matches!(
            mgr.get_plot("x"),
            Err(SeabornError::PlotNotFound(_))
        ));
    }

    #[test]
    fn test_theme_font_scale_applied_aaa() {
        // Arrange / Act
        let t = SeabornTheme::new("dark", "Blues")
            .unwrap()
            .with_font_scale(1.5);
        // Assert
        assert_eq!(t.font_scale, 1.5);
        assert_eq!(t.style, "dark");
        assert_eq!(t.palette, "Blues");
    }

    #[test]
    fn test_unthemed_plot_not_counted_aaa() {
        // Arrange
        let mut mgr = SeabornManager::new();
        mgr.add_plot(SeabornPlot::new("p1", SeabornPlotType::Boxplot, "data.csv"));
        // Act / Assert
        assert!(mgr.themed_plots().is_empty());
        assert!(mgr.get_plot("p1").unwrap().theme.is_none());
    }

    #[test]
    fn test_all_valid_palettes_accepted_aaa() {
        // Arrange / Act / Assert
        for pal in [
            "deep",
            "muted",
            "pastel",
            "bright",
            "dark",
            "colorblind",
            "Blues",
            "Reds",
            "viridis",
            "husl",
            "Set2",
        ] {
            assert!(SeabornTheme::new("style", pal).is_ok());
        }
    }

    #[test]
    fn test_plot_type_values_aaa() {
        // Arrange / Assert
        assert_eq!(SeabornPlotType::Heatmap, SeabornPlotType::Heatmap);
        assert_ne!(SeabornPlotType::Regplot, SeabornPlotType::Clustermap);
    }
}

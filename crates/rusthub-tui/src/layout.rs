//! Helpers de layout reutilizáveis para modais e painéis.

use ratatui::layout::{Constraint, Direction, Layout, Rect};

/// Calcula uma área retangular centralizada dentro de `r` com base em percentuais (`0..=100`).
pub fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let clamped_x = percent_x.min(100);
    let clamped_y = percent_y.min(100);

    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - clamped_y) / 2),
            Constraint::Percentage(clamped_y),
            Constraint::Percentage((100 - clamped_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - clamped_x) / 2),
            Constraint::Percentage(clamped_x),
            Constraint::Percentage((100 - clamped_x) / 2),
        ])
        .split(vertical[1])[1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_centered_rect_stays_within_parent() {
        let parent = Rect::new(0, 0, 100, 40);
        let modal = centered_rect(50, 50, parent);

        assert!(modal.x >= parent.x);
        assert!(modal.y >= parent.y);
        assert!(modal.x + modal.width <= parent.width);
        assert!(modal.y + modal.height <= parent.height);
        assert!(modal.width > 0 && modal.height > 0);
    }
}

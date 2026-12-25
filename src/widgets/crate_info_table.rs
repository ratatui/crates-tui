use itertools::Itertools;
use jiff::Timestamp;
use ratatui::{prelude::*, widgets::*};

use crate::config;

#[derive(Debug, Default)]
pub struct CrateInfo {
    crate_info: TableState,
}

impl CrateInfo {
    pub fn scroll_previous(&mut self) {
        let i = self
            .crate_info
            .selected()
            .map_or(0, |i| i.saturating_sub(1));
        self.crate_info.select(Some(i));
    }

    pub fn scroll_next(&mut self) {
        let i = self
            .crate_info
            .selected()
            .map_or(0, |i| i.saturating_add(1));
        self.crate_info.select(Some(i));
    }
}

pub struct CrateInfoTableWidget {
    crate_info: crates_io_api::CrateResponse,
}

impl CrateInfoTableWidget {
    pub fn new(crate_info: crates_io_api::CrateResponse) -> Self {
        Self { crate_info }
    }
}

/// Formats Unix seconds as a UTC date and time.
///
/// `crates_io_api` returns `chrono` types, so callers pass the seconds rather than the date itself.
fn format_timestamp(seconds: i64) -> String {
    Timestamp::from_second(seconds)
        .map(|timestamp| timestamp.strftime("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default()
}

impl StatefulWidget for CrateInfoTableWidget {
    type State = CrateInfo;
    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let ci = self.crate_info.clone();

        let created_at = format_timestamp(ci.crate_data.created_at.timestamp());
        let updated_at = format_timestamp(ci.crate_data.updated_at.timestamp());

        let mut rows = [
            ["Name", &ci.crate_data.name],
            ["Created At", &created_at],
            ["Updated At", &updated_at],
            ["Max Version", &ci.crate_data.max_version],
        ]
        .iter()
        .map(|row| {
            let cells = row.iter().map(|cell| Cell::from(*cell));
            Row::new(cells)
        })
        .collect_vec();
        let keywords = self
            .crate_info
            .keywords
            .iter()
            .map(|k| k.keyword.clone())
            .map(Line::from)
            .join(", ");
        let keywords = textwrap::wrap(&keywords, (area.width as f64 * 0.75) as usize)
            .iter()
            .map(|s| Line::from(s.to_string()))
            .collect_vec();
        let height = keywords.len();
        rows.push(
            Row::new(vec![
                Cell::from("Keywords"),
                Cell::from(Text::from(keywords)),
            ])
            .height(height as u16),
        );

        if let Some(description) = self.crate_info.crate_data.description {
            // assume description is wrapped in 75%
            let desc = textwrap::wrap(&description, (area.width as f64 * 0.75) as usize)
                .iter()
                .map(|s| Line::from(s.to_string()))
                .collect_vec();
            let height = desc.len();
            rows.push(
                Row::new(vec![
                    Cell::from("Description"),
                    Cell::from(Text::from(desc)),
                ])
                .height(height as u16),
            );
        }
        if let Some(homepage) = self.crate_info.crate_data.homepage {
            rows.push(Row::new(vec![Cell::from("Homepage"), Cell::from(homepage)]));
        }
        if let Some(repository) = self.crate_info.crate_data.repository {
            rows.push(Row::new(vec![
                Cell::from("Repository"),
                Cell::from(repository),
            ]));
        }
        if let Some(recent_downloads) = self.crate_info.crate_data.recent_downloads {
            rows.push(Row::new(vec![
                Cell::from("Recent Downloads"),
                Cell::from(recent_downloads.to_string()),
            ]));
        }
        if let Some(max_stable_version) = self.crate_info.crate_data.max_stable_version {
            rows.push(Row::new(vec![
                Cell::from("Max Stable Version"),
                Cell::from(max_stable_version),
            ]));
        }

        let selected_max = rows.len().saturating_sub(1);

        let widths = [Constraint::Fill(1), Constraint::Fill(4)];
        let table_widget = Table::new(rows, widths)
            .style(
                Style::default()
                    .fg(config::get().color.base05)
                    .bg(config::get().color.base00),
            )
            .block(Block::default().borders(Borders::ALL))
            .highlight_symbol("\u{2022} ")
            .row_highlight_style(config::get().color.base05)
            .highlight_spacing(HighlightSpacing::Always);

        if let Some(i) = state.crate_info.selected() {
            state.crate_info.select(Some(i.min(selected_max)));
        } else {
            state.crate_info.select(Some(0));
        }
        StatefulWidget::render(table_widget, area, buf, &mut state.crate_info);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_timestamp_in_utc() {
        assert_eq!(format_timestamp(1_417_459_625), "2014-12-01 18:47:05");
    }
}

use crate::buffer::{DataPoint, TimeSeriesBuffer};
use crate::ChartType;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart as RatatuiChart, Dataset, GraphType, Paragraph},
    Frame,
};

pub struct ChartRenderer {
    chart_type: ChartType,
    colors: Vec<Color>,
}

impl ChartRenderer {
    pub fn new(chart_type: ChartType) -> Self {
        Self {
            chart_type,
            colors: vec![
                Color::Cyan,
                Color::Yellow,
                Color::Green,
                Color::Magenta,
                Color::Blue,
                Color::Red,
                Color::White,
                Color::Gray,
            ],
        }
    }

    pub fn render(
        &self,
        frame: &mut Frame,
        area: Rect,
        buffer: &TimeSeriesBuffer,
        error_msg: Option<&str>,
    ) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(10),
                Constraint::Length(3),
                Constraint::Length(if error_msg.is_some() { 2 } else { 0 }),
            ])
            .split(area);

        let chart_area = chunks[0];
        let stats_area = chunks[1];
        let error_area = chunks[2];

        self.render_chart(frame, chart_area, buffer);
        self.render_stats(frame, stats_area, buffer);

        if let Some(msg) = error_msg {
            self.render_error(frame, error_area, msg);
        }
    }

    fn render_chart(&self, frame: &mut Frame, area: Rect, buffer: &TimeSeriesBuffer) {
        let data = buffer.get_data();
        if data.is_empty() {
            let block = Block::default()
                .title("Chart")
                .borders(Borders::ALL);
            let paragraph = Paragraph::new("No data yet...")
                .block(block)
                .alignment(Alignment::Center);
            frame.render_widget(paragraph, area);
            return;
        }

        let (y_min, y_max) = buffer.get_range().unwrap_or((0.0, 100.0));
        let y_range = y_max - y_min;
        let y_padding = y_range * 0.1;
        let y_bounds = [y_min - y_padding, y_max + y_padding];

        let series_names = buffer.get_series_names();

        // Pre-compute all data points
        let mut all_series_data: Vec<Vec<(f64, f64)>> = Vec::new();
        for series_idx in 0..series_names.len() {
            let points: Vec<(f64, f64)> = data
                .iter()
                .enumerate()
                .filter_map(|(i, point)| {
                    point.values.get(series_idx).and_then(|v| v.map(|val| (i as f64, val)))
                })
                .collect();
            all_series_data.push(points);
        }

        let datasets: Vec<Dataset> = series_names
            .iter()
            .enumerate()
            .filter_map(|(series_idx, name)| {
                if all_series_data[series_idx].is_empty() {
                    None
                } else {
                    let color = self.colors[series_idx % self.colors.len()];
                    Some(Dataset::default()
                        .name(name.clone())
                        .marker(symbols::Marker::Dot)
                        .graph_type(match self.chart_type {
                            ChartType::Line => GraphType::Line,
                            ChartType::Bar => GraphType::Line,
                        })
                        .style(Style::default().fg(color))
                        .data(&all_series_data[series_idx]))
                }
            })
            .collect();

        let x_labels = self.create_x_labels(data);
        let y_labels = self.create_y_labels(y_bounds);

        let chart = RatatuiChart::new(datasets)
            .block(
                Block::default()
                    .title("Time Series Chart")
                    .borders(Borders::ALL),
            )
            .x_axis(
                Axis::default()
                    .title("Time")
                    .style(Style::default().fg(Color::Gray))
                    .bounds([0.0, data.len() as f64])
                    .labels(x_labels),
            )
            .y_axis(
                Axis::default()
                    .title("Value")
                    .style(Style::default().fg(Color::Gray))
                    .bounds(y_bounds)
                    .labels(y_labels),
            );

        frame.render_widget(chart, area);
    }

    fn create_x_labels(&self, data: &std::collections::VecDeque<DataPoint>) -> Vec<Span> {
        if data.is_empty() {
            return vec![];
        }

        let count = 5.min(data.len());
        let step = data.len() / count;

        (0..count)
            .map(|i| {
                let idx = i * step;
                if let Some(point) = data.get(idx) {
                    Span::raw(point.timestamp.format("%H:%M:%S").to_string())
                } else {
                    Span::raw("")
                }
            })
            .collect()
    }

    fn create_y_labels(&self, bounds: [f64; 2]) -> Vec<Span> {
        let [min, max] = bounds;
        let steps = 5;
        let range = max - min;

        (0..=steps)
            .map(|i| {
                let val = min + (range * i as f64 / steps as f64);
                Span::raw(format!("{:.2}", val))
            })
            .collect()
    }

    fn render_stats(&self, frame: &mut Frame, area: Rect, buffer: &TimeSeriesBuffer) {
        let series_names = buffer.get_series_names();
        let mut text = Vec::new();

        for (idx, name) in series_names.iter().enumerate() {
            if let Some(stats) = buffer.get_stats(idx) {
                let color = self.colors[idx % self.colors.len()];
                let latest = stats.latest.map(|v| format!("{:.2}", v)).unwrap_or_else(|| "N/A".to_string());

                text.push(Span::styled(
                    format!("{}: ", name),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ));
                text.push(Span::raw(format!(
                    "Latest={} Min={:.2} Max={:.2} Avg={:.2}  ",
                    latest, stats.min, stats.max, stats.avg
                )));
            }
        }

        if text.is_empty() {
            text.push(Span::raw("No data"));
        }

        let paragraph = Paragraph::new(Line::from(text))
            .block(Block::default().borders(Borders::TOP))
            .alignment(Alignment::Left);

        frame.render_widget(paragraph, area);
    }

    fn render_error(&self, frame: &mut Frame, area: Rect, msg: &str) {
        let paragraph = Paragraph::new(msg)
            .style(Style::default().fg(Color::Red))
            .block(Block::default().borders(Borders::TOP));

        frame.render_widget(paragraph, area);
    }
}
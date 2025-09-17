use chrono::{DateTime, Local};
use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct DataPoint {
    pub timestamp: DateTime<Local>,
    pub values: Vec<Option<f64>>,
}

impl DataPoint {
    pub fn new(timestamp: DateTime<Local>, values: Vec<Option<f64>>) -> Self {
        Self { timestamp, values }
    }
}

#[derive(Debug, Clone)]
pub struct TimeSeriesBuffer {
    data: VecDeque<DataPoint>,
    max_size: usize,
    series_names: Vec<String>,
    series_count: usize,
}

impl TimeSeriesBuffer {
    pub fn new(max_size: usize) -> Self {
        Self {
            data: VecDeque::with_capacity(max_size),
            max_size,
            series_names: Vec::new(),
            series_count: 0,
        }
    }

    pub fn push(&mut self, point: DataPoint) {
        if self.series_count == 0 && !point.values.is_empty() {
            self.series_count = point.values.len();
            if self.series_names.is_empty() {
                self.series_names = (0..self.series_count)
                    .map(|i| format!("Series {}", i + 1))
                    .collect();
            }
        }

        if self.data.len() >= self.max_size {
            self.data.pop_front();
        }
        self.data.push_back(point);
    }

    pub fn set_series_names(&mut self, names: Vec<String>) {
        self.series_names = names;
    }

    pub fn get_series_names(&self) -> &[String] {
        &self.series_names
    }

    pub fn get_data(&self) -> &VecDeque<DataPoint> {
        &self.data
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn get_stats(&self, series_index: usize) -> Option<Stats> {
        if self.is_empty() || series_index >= self.series_count {
            return None;
        }

        let values: Vec<f64> = self.data
            .iter()
            .filter_map(|p| p.values.get(series_index).and_then(|v| *v))
            .collect();

        if values.is_empty() {
            return None;
        }

        let min = values.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let max = values.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        let sum: f64 = values.iter().sum();
        let avg = sum / values.len() as f64;

        let latest = self.data
            .back()
            .and_then(|p| p.values.get(series_index).and_then(|v| *v));

        Some(Stats {
            min,
            max,
            avg,
            latest,
            count: values.len(),
        })
    }

    pub fn get_range(&self) -> Option<(f64, f64)> {
        if self.is_empty() {
            return None;
        }

        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;

        for point in &self.data {
            for value in &point.values {
                if let Some(v) = value {
                    min = min.min(*v);
                    max = max.max(*v);
                }
            }
        }

        if min.is_infinite() || max.is_infinite() {
            None
        } else {
            Some((min, max))
        }
    }
}

#[derive(Debug, Clone)]
pub struct Stats {
    pub min: f64,
    pub max: f64,
    pub avg: f64,
    pub latest: Option<f64>,
    pub count: usize,
}
use crate::error::{Error, Result};
use chrono::{DateTime, Local};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct ParseConfig {
    pub delimiter: String,
    pub json_fields: Option<Vec<String>>,
    pub has_timestamp: bool,
}

impl ParseConfig {
    pub fn new(delimiter: String, json_fields: Option<String>) -> Self {
        let json_fields = json_fields.map(|s| {
            s.split(',')
                .map(|s| s.trim().to_string())
                .collect()
        });

        Self {
            delimiter,
            json_fields,
            has_timestamp: false,
        }
    }
}

pub fn parse_line(line: &str, config: &ParseConfig) -> Result<(Option<DateTime<Local>>, Vec<Option<f64>>)> {
    let line = line.trim();
    if line.is_empty() {
        return Ok((None, vec![]));
    }

    if let Ok(json_val) = serde_json::from_str::<Value>(line) {
        parse_json(&json_val, config)
    } else if let Ok(num) = line.parse::<f64>() {
        Ok((Some(Local::now()), vec![Some(num)]))
    } else {
        parse_delimited(line, config)
    }
}

fn parse_json(json: &Value, config: &ParseConfig) -> Result<(Option<DateTime<Local>>, Vec<Option<f64>>)> {
    let timestamp = Some(Local::now());

    if let Some(fields) = &config.json_fields {
        let mut values = Vec::new();

        for field in fields {
            let value = if field.starts_with('$') || field.starts_with('.') {
                let path = if field.starts_with('$') {
                    field.clone()
                } else {
                    format!("${}", field)
                };

                // For now, fall back to simple field extraction
                // jsonpath-rust API has changed significantly
                extract_number_from_json_path(json, field)
            } else {
                extract_number_from_json_path(json, field)
            };

            values.push(value);
        }

        Ok((timestamp, values))
    } else if let Some(num) = json.as_f64() {
        Ok((timestamp, vec![Some(num)]))
    } else {
        let value = extract_any_number(json);
        Ok((timestamp, vec![value]))
    }
}

fn extract_number_from_json_path(json: &Value, path: &str) -> Option<f64> {
    let parts: Vec<&str> = path.split('.').collect();
    let mut current = json;

    for part in parts {
        if let Some(next) = current.get(part) {
            current = next;
        } else {
            return None;
        }
    }

    current.as_f64()
        .or_else(|| current.as_i64().map(|i| i as f64))
        .or_else(|| current.as_u64().map(|u| u as f64))
        .or_else(|| current.as_str().and_then(|s| s.parse::<f64>().ok()))
}


fn extract_any_number(json: &Value) -> Option<f64> {
    match json {
        Value::Number(n) => n.as_f64(),
        Value::Object(map) => {
            for (_key, value) in map {
                if let Some(num) = extract_any_number(value) {
                    return Some(num);
                }
            }
            None
        }
        _ => None,
    }
}

fn parse_delimited(line: &str, config: &ParseConfig) -> Result<(Option<DateTime<Local>>, Vec<Option<f64>>)> {
    let parts: Vec<&str> = if config.delimiter == " " {
        line.split_whitespace().collect()
    } else {
        line.split(&config.delimiter).map(|s| s.trim()).collect()
    };

    if parts.is_empty() {
        return Ok((None, vec![]));
    }

    let (timestamp, value_start) = if config.has_timestamp && parts.len() > 1 {
        match parse_timestamp(parts[0]) {
            Ok(ts) => (Some(ts), 1),
            Err(_) => (Some(Local::now()), 0),
        }
    } else {
        (Some(Local::now()), 0)
    };

    let values: Vec<Option<f64>> = parts[value_start..]
        .iter()
        .map(|s| s.parse::<f64>().ok())
        .collect();

    if values.is_empty() || values.iter().all(|v| v.is_none()) {
        return Err(Error::Parse(format!("No numeric values found in: {}", line)));
    }

    Ok((timestamp, values))
}

fn parse_timestamp(s: &str) -> Result<DateTime<Local>> {
    if let Ok(ts) = s.parse::<i64>() {
        if ts > 1_000_000_000_000 {
            Ok(DateTime::from_timestamp_millis(ts)
                .map(|dt| dt.with_timezone(&Local))
                .ok_or_else(|| Error::Parse("Invalid timestamp".to_string()))?)
        } else {
            Ok(DateTime::from_timestamp(ts, 0)
                .map(|dt| dt.with_timezone(&Local))
                .ok_or_else(|| Error::Parse("Invalid timestamp".to_string()))?)
        }
    } else if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        Ok(dt.with_timezone(&Local))
    } else {
        Err(Error::Parse(format!("Cannot parse timestamp: {}", s)))
    }
}
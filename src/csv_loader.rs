use csv::Reader;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

use crate::errors::{GraphError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvData {
    pub headers: Vec<String>,
    pub records: Vec<HashMap<String, String>>,
    pub filename: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnInfo {
    pub name: String,
    pub sample_values: Vec<String>,
    pub unique_count: usize,
}

impl CsvData {
    /// Load CSV data from file path
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref();
        let filename = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("unknown")
            .to_string();

        let file = File::open(path).map_err(|_| GraphError::FileNotFound {
            path: path.display().to_string(),
        })?;

        let mut reader = Reader::from_reader(file);
        let headers = reader.headers()?.clone();
        let headers: Vec<String> = headers.iter().map(|h| h.to_string()).collect();

        let mut records = Vec::new();
        for result in reader.records() {
            let record = result?;
            let mut row = HashMap::new();

            for (i, field) in record.iter().enumerate() {
                if let Some(header) = headers.get(i) {
                    row.insert(header.clone(), field.to_string());
                }
            }
            records.push(row);
        }

        Ok(CsvData {
            headers,
            records,
            filename,
        })
    }

    /// Get column information for UI display
    pub fn get_column_info(&self) -> Vec<ColumnInfo> {
        self.headers
            .iter()
            .map(|header| {
                let values: Vec<String> = self
                    .records
                    .iter()
                    .filter_map(|record| record.get(header))
                    .take(5) // Sample first 5 values
                    .cloned()
                    .collect();

                let unique_count = self
                    .records
                    .iter()
                    .filter_map(|record| record.get(header))
                    .collect::<std::collections::HashSet<_>>()
                    .len();

                ColumnInfo {
                    name: header.clone(),
                    sample_values: values,
                    unique_count,
                }
            })
            .collect()
    }

    /// Validate that selected columns exist
    pub fn validate_columns(&self, columns: &[String]) -> Result<()> {
        for column in columns {
            if !self.headers.contains(column) {
                return Err(GraphError::InvalidColumn {
                    column: column.clone(),
                });
            }
        }
        Ok(())
    }

    /// Get unique values for a column (for grouping/relationships)
    #[allow(dead_code)]
    pub fn get_unique_values(&self, column: &str) -> Result<Vec<String>> {
        if !self.headers.contains(&column.to_string()) {
            return Err(GraphError::InvalidColumn {
                column: column.to_string(),
            });
        }

        let unique_values: std::collections::HashSet<String> = self
            .records
            .iter()
            .filter_map(|record| record.get(column))
            .cloned()
            .collect();

        Ok(unique_values.into_iter().collect())
    }
}

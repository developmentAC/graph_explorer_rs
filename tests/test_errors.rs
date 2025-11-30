use graph_explorer::errors::{GraphError, Result};

#[test]
fn test_csv_error() {
    // Create a CSV parsing error by trying to parse invalid CSV
    let invalid_csv = "header1,header2\nvalue1"; // Missing second value
    let mut reader = csv::Reader::from_reader(invalid_csv.as_bytes());

    // Try to read all records - this should fail
    for result in reader.records() {
        match result {
            Err(csv_error) => {
                let graph_error: GraphError = csv_error.into();
                match graph_error {
                    GraphError::CsvError(_) => {
                        // Expected - test passes
                        return;
                    }
                    _ => panic!("Expected CsvError variant"),
                }
            }
            Ok(_) => continue, // Keep looking for an error
        }
    }
    panic!("Expected CSV parsing to fail");
}

#[test]
fn test_io_error() {
    let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "File not found");
    let graph_error: GraphError = io_error.into();

    match graph_error {
        GraphError::IoError(_) => {
            // Expected
        }
        _ => panic!("Expected IoError variant"),
    }
}

#[test]
fn test_serialization_error() {
    // Create a malformed JSON to trigger a serialization error
    let json_str = "{ invalid json }";
    let result: std::result::Result<serde_json::Value, serde_json::Error> =
        serde_json::from_str(json_str);

    match result {
        Err(serde_error) => {
            let graph_error: GraphError = serde_error.into();
            match graph_error {
                GraphError::SerializationError(_) => {
                    // Expected
                }
                _ => panic!("Expected SerializationError variant"),
            }
        }
        Ok(_) => panic!("Expected JSON parsing to fail"),
    }
}

#[test]
fn test_graph_operation_error() {
    let error = GraphError::GraphOperationError {
        message: "Test operation failed".to_string(),
    };

    let error_message = format!("{}", error);
    assert!(error_message.contains("Test operation failed"));
}

#[test]
fn test_file_not_found_error() {
    let error = GraphError::FileNotFound {
        path: "/path/to/missing/file.csv".to_string(),
    };

    let error_message = format!("{}", error);
    assert!(error_message.contains("File not found"));
    assert!(error_message.contains("/path/to/missing/file.csv"));
}

#[test]
fn test_invalid_column_error() {
    let error = GraphError::InvalidColumn {
        column: "nonexistent_column".to_string(),
    };

    let error_message = format!("{}", error);
    assert!(error_message.contains("Invalid column selection"));
    assert!(error_message.contains("nonexistent_column"));
}

#[test]
fn test_network_error() {
    let error = GraphError::NetworkError("Connection timeout".to_string());

    let error_message = format!("{}", error);
    assert!(error_message.contains("Network error"));
    assert!(error_message.contains("Connection timeout"));
}

#[test]
fn test_result_type() {
    // Test successful result
    let success: Result<i32> = Ok(42);
    assert!(success.is_ok());
    assert_eq!(success.unwrap(), 42);

    // Test error result
    let error: Result<i32> = Err(GraphError::GraphOperationError {
        message: "Test error".to_string(),
    });
    assert!(error.is_err());
}

#[test]
fn test_error_chain() {
    // Test that errors can be chained properly
    fn inner_function() -> Result<()> {
        Err(GraphError::GraphOperationError {
            message: "Inner error".to_string(),
        })
    }

    fn outer_function() -> Result<()> {
        inner_function()?;
        Ok(())
    }

    let result = outer_function();
    assert!(result.is_err());
}

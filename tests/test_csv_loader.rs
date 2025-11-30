use graph_explorer::csv_loader::CsvData;
use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn test_csv_data_from_file_success() {
    // Create a temporary CSV file
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "id,name,category").unwrap();
    writeln!(temp_file, "1,Alice,A").unwrap();
    writeln!(temp_file, "2,Bob,B").unwrap();
    writeln!(temp_file, "3,Charlie,A").unwrap();

    // Load the CSV data
    let csv_data = CsvData::from_file(temp_file.path()).unwrap();

    // Verify the data
    assert_eq!(csv_data.headers, vec!["id", "name", "category"]);
    assert_eq!(csv_data.records.len(), 3);
    assert_eq!(csv_data.records[0]["id"], "1");
    assert_eq!(csv_data.records[0]["name"], "Alice");
    assert_eq!(csv_data.records[0]["category"], "A");
}

#[test]
fn test_csv_data_file_not_found() {
    let result = CsvData::from_file("non_existent_file.csv");
    assert!(result.is_err());
}

#[test]
fn test_get_column_info() {
    // Create a temporary CSV file
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "id,name,category").unwrap();
    writeln!(temp_file, "1,Alice,A").unwrap();
    writeln!(temp_file, "2,Bob,B").unwrap();
    writeln!(temp_file, "3,Charlie,A").unwrap();

    let csv_data = CsvData::from_file(temp_file.path()).unwrap();
    let column_info = csv_data.get_column_info();

    assert_eq!(column_info.len(), 3);
    assert_eq!(column_info[0].name, "id");
    assert_eq!(column_info[0].unique_count, 3);
    assert_eq!(column_info[2].name, "category");
    assert_eq!(column_info[2].unique_count, 2); // A and B
}

#[test]
fn test_validate_columns_valid() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "id,name,category").unwrap();
    writeln!(temp_file, "1,Alice,A").unwrap();

    let csv_data = CsvData::from_file(temp_file.path()).unwrap();
    let result = csv_data.validate_columns(&["id".to_string(), "name".to_string()]);
    assert!(result.is_ok());
}

#[test]
fn test_validate_columns_invalid() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "id,name,category").unwrap();
    writeln!(temp_file, "1,Alice,A").unwrap();

    let csv_data = CsvData::from_file(temp_file.path()).unwrap();
    let result = csv_data.validate_columns(&["invalid_column".to_string()]);
    assert!(result.is_err());
}

#[test]
fn test_get_unique_values() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "id,name,category").unwrap();
    writeln!(temp_file, "1,Alice,A").unwrap();
    writeln!(temp_file, "2,Bob,B").unwrap();
    writeln!(temp_file, "3,Charlie,A").unwrap();

    let csv_data = CsvData::from_file(temp_file.path()).unwrap();
    let unique_values = csv_data.get_unique_values("category").unwrap();

    assert_eq!(unique_values.len(), 2);
    assert!(unique_values.contains(&"A".to_string()));
    assert!(unique_values.contains(&"B".to_string()));
}

#[test]
fn test_get_unique_values_invalid_column() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "id,name,category").unwrap();
    writeln!(temp_file, "1,Alice,A").unwrap();

    let csv_data = CsvData::from_file(temp_file.path()).unwrap();
    let result = csv_data.get_unique_values("invalid_column");
    assert!(result.is_err());
}

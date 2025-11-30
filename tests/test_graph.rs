use graph_explorer::csv_loader::CsvData;
use graph_explorer::graph::{GraphBuilder, GraphEdge, GraphNode};
use std::collections::HashMap;
use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn test_graph_builder_new() {
    let builder = GraphBuilder::new();
    assert_eq!(builder.graph.node_count(), 0);
    assert_eq!(builder.graph.edge_count(), 0);
    assert!(builder.node_map.is_empty());
    assert!(builder.node_data.is_empty());
    assert!(builder.edge_data.is_empty());
}

#[test]
fn test_add_node() {
    let mut builder = GraphBuilder::new();
    let node = GraphNode {
        id: "test_node".to_string(),
        label: "Test Node".to_string(),
        attributes: HashMap::new(),
        color: "#ff0000".to_string(),
        size: 10.0,
    };

    let result = builder.add_node(node.clone());
    assert!(result.is_ok());
    assert_eq!(builder.graph.node_count(), 1);
    assert!(builder.node_map.contains_key("test_node"));

    // Try adding the same node again - should fail
    let result2 = builder.add_node(node);
    assert!(result2.is_err());
}

#[test]
fn test_add_edge() {
    let mut builder = GraphBuilder::new();

    // Add two nodes first
    let node1 = GraphNode {
        id: "node1".to_string(),
        label: "Node 1".to_string(),
        attributes: HashMap::new(),
        color: "#ff0000".to_string(),
        size: 10.0,
    };
    let node2 = GraphNode {
        id: "node2".to_string(),
        label: "Node 2".to_string(),
        attributes: HashMap::new(),
        color: "#00ff00".to_string(),
        size: 10.0,
    };

    builder.add_node(node1).unwrap();
    builder.add_node(node2).unwrap();

    // Add edge between them
    let edge = GraphEdge {
        id: "edge1".to_string(),
        label: "Edge 1".to_string(),
        weight: 1.0,
        color: "#0000ff".to_string(),
    };

    let result = builder.add_edge("node1", "node2", edge);
    assert!(result.is_ok());
    assert_eq!(builder.graph.edge_count(), 1);
}

#[test]
fn test_add_edge_missing_nodes() {
    let mut builder = GraphBuilder::new();

    let edge = GraphEdge {
        id: "edge1".to_string(),
        label: "Edge 1".to_string(),
        weight: 1.0,
        color: "#0000ff".to_string(),
    };

    // Try to add edge without nodes
    let result = builder.add_edge("missing1", "missing2", edge);
    assert!(result.is_err());
}

#[test]
fn test_remove_node() {
    let mut builder = GraphBuilder::new();

    let node = GraphNode {
        id: "test_node".to_string(),
        label: "Test Node".to_string(),
        attributes: HashMap::new(),
        color: "#ff0000".to_string(),
        size: 10.0,
    };

    builder.add_node(node).unwrap();
    assert_eq!(builder.graph.node_count(), 1);

    let result = builder.remove_node("test_node");
    assert!(result.is_ok());
    assert_eq!(builder.graph.node_count(), 0);
    assert!(!builder.node_map.contains_key("test_node"));
}

#[test]
fn test_remove_nonexistent_node() {
    let mut builder = GraphBuilder::new();
    let result = builder.remove_node("nonexistent");
    assert!(result.is_err());
}

#[test]
fn test_from_csv_data() {
    // Create test CSV data
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "id,name,category").unwrap();
    writeln!(temp_file, "1,Alice,A").unwrap();
    writeln!(temp_file, "2,Bob,B").unwrap();
    writeln!(temp_file, "3,Charlie,A").unwrap();

    let csv_data = CsvData::from_file(temp_file.path()).unwrap();

    let result = GraphBuilder::from_csv_data(&csv_data, "id", "name", &["category".to_string()]);

    assert!(result.is_ok());
    let builder = result.unwrap();

    // Should have 3 nodes (one for each person)
    assert_eq!(builder.graph.node_count(), 3);

    // Should have edges between nodes with same category
    // Alice and Charlie both have category A, so there should be at least one edge
    assert!(builder.graph.edge_count() > 0);
}

#[test]
fn test_from_csv_data_invalid_columns() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "id,name,category").unwrap();
    writeln!(temp_file, "1,Alice,A").unwrap();

    let csv_data = CsvData::from_file(temp_file.path()).unwrap();

    let result = GraphBuilder::from_csv_data(
        &csv_data,
        "invalid_column",
        "name",
        &["category".to_string()],
    );

    assert!(result.is_err());
}

#[test]
fn test_to_graph_data() {
    let mut builder = GraphBuilder::new();

    let node = GraphNode {
        id: "test_node".to_string(),
        label: "Test Node".to_string(),
        attributes: HashMap::new(),
        color: "#ff0000".to_string(),
        size: 10.0,
    };

    builder.add_node(node).unwrap();

    let graph_data = builder.to_graph_data("test.csv", &[]);
    assert_eq!(graph_data.nodes.len(), 1);
    assert_eq!(graph_data.nodes[0].id, "test_node");
    assert_eq!(graph_data.metadata.filename, "test.csv");
    assert_eq!(graph_data.metadata.node_count, 1);
    assert_eq!(graph_data.metadata.edge_count, 0);
}

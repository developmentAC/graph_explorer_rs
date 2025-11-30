use graph_explorer::database::GraphDatabase;
use graph_explorer::graph::{GraphData, GraphEdgeWithNodes, GraphMetadata, GraphNode};
use std::collections::HashMap;
use tempfile::NamedTempFile;

fn create_test_graph_data() -> GraphData {
    let mut attributes1 = HashMap::new();
    attributes1.insert("type".to_string(), "person".to_string());

    let mut attributes2 = HashMap::new();
    attributes2.insert("type".to_string(), "organization".to_string());

    let nodes = vec![
        GraphNode {
            id: "1".to_string(),
            label: "Alice".to_string(),
            attributes: attributes1,
            color: "#ff0000".to_string(),
            size: 10.0,
        },
        GraphNode {
            id: "2".to_string(),
            label: "Bob".to_string(),
            attributes: attributes2,
            color: "#00ff00".to_string(),
            size: 15.0,
        },
    ];

    let edges = vec![GraphEdgeWithNodes {
        id: "edge1".to_string(),
        source: "1".to_string(),
        target: "2".to_string(),
        label: "knows".to_string(),
        weight: 1.0,
        color: "#0000ff".to_string(),
    }];

    let metadata = GraphMetadata {
        filename: "test.csv".to_string(),
        node_count: 2,
        edge_count: 1,
        graph_type: "undirected".to_string(),
        created_at: "2023-01-01T00:00:00Z".to_string(),
        columns_used: vec!["id".to_string(), "name".to_string()],
    };

    GraphData {
        nodes,
        edges,
        metadata,
    }
}

#[test]
fn test_get_save_formats() {
    let formats = GraphDatabase::get_save_formats();
    assert!(!formats.is_empty());

    let json_format = formats.iter().find(|f| f.format == "JSON");
    assert!(json_format.is_some());
    assert_eq!(json_format.unwrap().extension, "json");
}

#[test]
fn test_save_and_load_json() {
    let graph_data = create_test_graph_data();
    let temp_file = NamedTempFile::new().unwrap();

    // Save to JSON
    let save_result = GraphDatabase::save_as_json(&graph_data, temp_file.path());
    assert!(save_result.is_ok());

    // Load from JSON
    let load_result = GraphDatabase::load_from_json(temp_file.path());
    assert!(load_result.is_ok());

    let loaded_data = load_result.unwrap();
    assert_eq!(loaded_data.nodes.len(), graph_data.nodes.len());
    assert_eq!(loaded_data.edges.len(), graph_data.edges.len());
    assert_eq!(loaded_data.metadata.filename, graph_data.metadata.filename);
}

#[test]
fn test_load_from_nonexistent_json() {
    let result = GraphDatabase::load_from_json("nonexistent.json");
    assert!(result.is_err());
}

#[test]
fn test_save_as_graphml() {
    let graph_data = create_test_graph_data();
    let temp_file = NamedTempFile::new().unwrap();

    let result = GraphDatabase::save_as_graphml(&graph_data, temp_file.path());
    assert!(result.is_ok());

    // Verify file was created and has content
    let content = std::fs::read_to_string(temp_file.path()).unwrap();
    assert!(content.contains("<?xml"));
    assert!(content.contains("graphml"));
    assert!(content.contains("Alice"));
    assert!(content.contains("Bob"));
}

#[test]
fn test_save_as_csv() {
    let graph_data = create_test_graph_data();
    let temp_dir = tempfile::tempdir().unwrap();
    let base_path = temp_dir.path().join("test");

    let result = GraphDatabase::save_as_csv(&graph_data, &base_path);
    assert!(result.is_ok());

    // Check that both nodes.csv and edges.csv were created
    let nodes_path = temp_dir.path().join("test_nodes.csv");
    let edges_path = temp_dir.path().join("test_edges.csv");

    assert!(nodes_path.exists());
    assert!(edges_path.exists());

    // Verify content
    let nodes_content = std::fs::read_to_string(nodes_path).unwrap();
    assert!(nodes_content.contains("Alice"));
    assert!(nodes_content.contains("Bob"));

    let edges_content = std::fs::read_to_string(edges_path).unwrap();
    assert!(edges_content.contains("knows"));
}

#[test]
fn test_load_graph_builder() {
    let graph_data = create_test_graph_data();
    let result = GraphDatabase::load_graph_builder(&graph_data);

    assert!(result.is_ok());
    let builder = result.unwrap();

    assert_eq!(builder.graph.node_count(), 2);
    assert_eq!(builder.graph.edge_count(), 1);
    assert!(builder.node_map.contains_key("1"));
    assert!(builder.node_map.contains_key("2"));
}

#[test]
fn test_update_node() {
    let graph_data = create_test_graph_data();
    let mut builder = GraphDatabase::load_graph_builder(&graph_data).unwrap();

    let mut updates = HashMap::new();
    updates.insert("label".to_string(), "Alice Updated".to_string());
    updates.insert("color".to_string(), "#ffff00".to_string());

    let result = GraphDatabase::update_node(&mut builder, "1", updates);
    assert!(result.is_ok());

    // Verify the update worked
    let node_idx = builder.node_map["1"];
    let updated_node = &builder.node_data[&node_idx];
    assert_eq!(updated_node.label, "Alice Updated");
    assert_eq!(updated_node.color, "#ffff00");
}

#[test]
fn test_update_nonexistent_node() {
    let graph_data = create_test_graph_data();
    let mut builder = GraphDatabase::load_graph_builder(&graph_data).unwrap();

    let updates = HashMap::new();
    let result = GraphDatabase::update_node(&mut builder, "999", updates);
    assert!(result.is_err());
}

#[test]
fn test_delete_edge() {
    let graph_data = create_test_graph_data();
    let mut builder = GraphDatabase::load_graph_builder(&graph_data).unwrap();

    assert_eq!(builder.graph.edge_count(), 1);

    let result = GraphDatabase::delete_edge(&mut builder, "1", "2");
    assert!(result.is_ok());

    assert_eq!(builder.graph.edge_count(), 0);
}

#[test]
fn test_delete_nonexistent_edge() {
    let graph_data = create_test_graph_data();
    let mut builder = GraphDatabase::load_graph_builder(&graph_data).unwrap();

    let result = GraphDatabase::delete_edge(&mut builder, "999", "888");
    assert!(result.is_err());
}

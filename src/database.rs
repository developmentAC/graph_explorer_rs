use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::errors::{GraphError, Result};
use crate::graph::{GraphBuilder, GraphData, GraphEdge};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveFormat {
    pub format: String,
    pub extension: String,
    pub description: String,
}

pub struct GraphDatabase;

impl GraphDatabase {
    /// Get available save formats
    #[allow(dead_code)]
    pub fn get_save_formats() -> Vec<SaveFormat> {
        vec![
            SaveFormat {
                format: "JSON".to_string(),
                extension: "json".to_string(),
                description: "Graph data in JSON format".to_string(),
            },
            SaveFormat {
                format: "GraphML".to_string(),
                extension: "graphml".to_string(),
                description: "Graph Markup Language format".to_string(),
            },
            SaveFormat {
                format: "CSV".to_string(),
                extension: "csv".to_string(),
                description: "Nodes and edges as CSV files".to_string(),
            },
        ]
    }

    /// Save graph data in JSON format
    pub fn save_as_json<P: AsRef<Path>>(graph_data: &GraphData, path: P) -> Result<()> {
        let json_string = serde_json::to_string_pretty(graph_data)?;
        fs::write(path, json_string)?;
        Ok(())
    }

    /// Load graph data from JSON format
    #[allow(dead_code)]
    pub fn load_from_json<P: AsRef<Path>>(path: P) -> Result<GraphData> {
        let json_string =
            fs::read_to_string(path.as_ref()).map_err(|_| GraphError::FileNotFound {
                path: path.as_ref().display().to_string(),
            })?;
        let graph_data: GraphData = serde_json::from_str(&json_string)?;
        Ok(graph_data)
    }

    /// Save graph data in GraphML format
    pub fn save_as_graphml<P: AsRef<Path>>(graph_data: &GraphData, path: P) -> Result<()> {
        let graphml_content = Self::generate_graphml(graph_data)?;
        fs::write(path, graphml_content)?;
        Ok(())
    }

    /// Save graph data as CSV files (nodes.csv and edges.csv)
    pub fn save_as_csv<P: AsRef<Path>>(graph_data: &GraphData, base_path: P) -> Result<()> {
        let base_path = base_path.as_ref();
        let nodes_path = base_path.with_file_name(format!(
            "{}_nodes.csv",
            base_path.file_stem().unwrap_or_default().to_string_lossy()
        ));
        let edges_path = base_path.with_file_name(format!(
            "{}_edges.csv",
            base_path.file_stem().unwrap_or_default().to_string_lossy()
        ));

        // Save nodes
        let mut nodes_csv = String::new();
        nodes_csv.push_str("id,label,color,size\n");
        for node in &graph_data.nodes {
            nodes_csv.push_str(&format!(
                "{},{},{},{}\n",
                Self::escape_csv_field(&node.id),
                Self::escape_csv_field(&node.label),
                Self::escape_csv_field(&node.color),
                node.size
            ));
        }
        fs::write(nodes_path, nodes_csv)?;

        // Save edges
        let mut edges_csv = String::new();
        edges_csv.push_str("id,source,target,label,weight,color\n");
        for edge in &graph_data.edges {
            edges_csv.push_str(&format!(
                "{},{},{},{},{},{}\n",
                Self::escape_csv_field(&edge.id),
                Self::escape_csv_field(&edge.source),
                Self::escape_csv_field(&edge.target),
                Self::escape_csv_field(&edge.label),
                edge.weight,
                Self::escape_csv_field(&edge.color)
            ));
        }
        fs::write(edges_path, edges_csv)?;

        Ok(())
    }

    /// Create a new graph builder from saved data
    #[allow(dead_code)]
    pub fn load_graph_builder(graph_data: &GraphData) -> Result<GraphBuilder> {
        let mut builder = GraphBuilder::new();

        // Add nodes
        for node in &graph_data.nodes {
            builder.add_node(node.clone())?;
        }

        // Add edges
        for edge in &graph_data.edges {
            let graph_edge = GraphEdge {
                id: edge.id.clone(),
                label: edge.label.clone(),
                weight: edge.weight,
                color: edge.color.clone(),
            };

            builder.add_edge(&edge.source, &edge.target, graph_edge)?;
        }

        Ok(builder)
    }

    /// Update node in graph
    #[allow(dead_code)]
    pub fn update_node(
        builder: &mut GraphBuilder,
        node_id: &str,
        updates: HashMap<String, String>,
    ) -> Result<()> {
        let node_idx =
            builder
                .node_map
                .get(node_id)
                .ok_or_else(|| GraphError::GraphOperationError {
                    message: format!("Node '{}' not found", node_id),
                })?;

        if let Some(node) = builder.node_data.get_mut(node_idx) {
            for (key, value) in updates {
                match key.as_str() {
                    "label" => node.label = value,
                    "color" => node.color = value,
                    "size" => {
                        node.size = value.parse().unwrap_or(node.size);
                    }
                    _ => {
                        node.attributes.insert(key, value);
                    }
                }
            }
        }

        Ok(())
    }

    /// Delete edge between two nodes
    #[allow(dead_code)]
    pub fn delete_edge(builder: &mut GraphBuilder, source_id: &str, target_id: &str) -> Result<()> {
        let source_idx =
            builder
                .node_map
                .get(source_id)
                .ok_or_else(|| GraphError::GraphOperationError {
                    message: format!("Source node '{}' not found", source_id),
                })?;

        let target_idx =
            builder
                .node_map
                .get(target_id)
                .ok_or_else(|| GraphError::GraphOperationError {
                    message: format!("Target node '{}' not found", target_id),
                })?;

        if let Some(edge_idx) = builder.graph.find_edge(*source_idx, *target_idx) {
            builder.edge_data.remove(&edge_idx);
            builder.graph.remove_edge(edge_idx);
        }

        Ok(())
    }

    // Helper methods
    fn generate_graphml(graph_data: &GraphData) -> Result<String> {
        let mut graphml = String::new();

        graphml.push_str(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<graphml xmlns="http://graphml.graphdrawing.org/xmlns"
         xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
         xsi:schemaLocation="http://graphml.graphdrawing.org/xmlns
         http://graphml.graphdrawing.org/xmlns/1.0/graphml.xsd">
  
  <key id="label" for="node" attr.name="label" attr.type="string"/>
  <key id="color" for="node" attr.name="color" attr.type="string"/>
  <key id="size" for="node" attr.name="size" attr.type="float"/>
  <key id="weight" for="edge" attr.name="weight" attr.type="float"/>
  <key id="edgecolor" for="edge" attr.name="color" attr.type="string"/>
  
  <graph id="G" edgedefault="undirected">
"#,
        );

        // Add nodes
        for node in &graph_data.nodes {
            graphml.push_str(&format!(
                r#"    <node id="{}">
      <data key="label">{}</data>
      <data key="color">{}</data>
      <data key="size">{}</data>
    </node>
"#,
                Self::escape_xml(&node.id),
                Self::escape_xml(&node.label),
                Self::escape_xml(&node.color),
                node.size
            ));
        }

        // Add edges
        for edge in &graph_data.edges {
            graphml.push_str(&format!(
                r#"    <edge source="{}" target="{}">
      <data key="weight">{}</data>
      <data key="edgecolor">{}</data>
    </edge>
"#,
                Self::escape_xml(&edge.source),
                Self::escape_xml(&edge.target),
                edge.weight,
                Self::escape_xml(&edge.color)
            ));
        }

        graphml.push_str("  </graph>\n</graphml>");
        Ok(graphml)
    }

    fn escape_xml(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#39;")
    }

    fn escape_csv_field(text: &str) -> String {
        if text.contains(',') || text.contains('"') || text.contains('\n') {
            format!("\"{}\"", text.replace('"', "\"\""))
        } else {
            text.to_string()
        }
    }
}

use petgraph::graph::{EdgeIndex, NodeIndex};
use petgraph::{Graph, Undirected};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::csv_loader::CsvData;
use crate::errors::{GraphError, Result};

pub type GraphType = Graph<GraphNode, GraphEdge, Undirected>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub attributes: HashMap<String, String>,
    pub color: String,
    pub size: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub id: String,
    pub label: String,
    pub weight: f32,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphData {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdgeWithNodes>,
    pub metadata: GraphMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdgeWithNodes {
    pub id: String,
    pub source: String,
    pub target: String,
    pub label: String,
    pub weight: f32,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphMetadata {
    pub filename: String,
    pub node_count: usize,
    pub edge_count: usize,
    pub graph_type: String,
    pub created_at: String,
    pub columns_used: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct GraphBuilder {
    pub graph: GraphType,
    pub node_map: HashMap<String, NodeIndex>,
    pub node_data: HashMap<NodeIndex, GraphNode>,
    pub edge_data: HashMap<EdgeIndex, GraphEdge>,
}

impl GraphBuilder {
    pub fn new() -> Self {
        Self {
            graph: Graph::new_undirected(),
            node_map: HashMap::new(),
            node_data: HashMap::new(),
            edge_data: HashMap::new(),
        }
    }

    /// Create a graph from CSV data using specified columns for relationships
    pub fn from_csv_data(
        csv_data: &CsvData,
        id_column: &str,
        label_column: &str,
        relationship_columns: &[String],
    ) -> Result<Self> {
        csv_data.validate_columns(&[id_column.to_string(), label_column.to_string()])?;
        csv_data.validate_columns(relationship_columns)?;

        let mut builder = GraphBuilder::new();

        // First pass: create all nodes
        for record in &csv_data.records {
            let id = record
                .get(id_column)
                .ok_or_else(|| GraphError::InvalidColumn {
                    column: id_column.to_string(),
                })?;

            let label = record
                .get(label_column)
                .ok_or_else(|| GraphError::InvalidColumn {
                    column: label_column.to_string(),
                })?;

            if !builder.node_map.contains_key(id) {
                let node = GraphNode {
                    id: id.clone(),
                    label: label.clone(),
                    attributes: record.clone(),
                    color: Self::generate_color_for_node(id),
                    size: 10.0,
                };

                let node_index = builder.graph.add_node(node.clone());
                builder.node_map.insert(id.clone(), node_index);
                builder.node_data.insert(node_index, node);
            }
        }

        // Second pass: create edges based on shared relationships
        builder.create_relationship_edges(csv_data, id_column, relationship_columns)?;

        Ok(builder)
    }

    fn create_relationship_edges(
        &mut self,
        csv_data: &CsvData,
        id_column: &str,
        relationship_columns: &[String],
    ) -> Result<()> {
        // Group records by relationship values
        for rel_column in relationship_columns {
            let mut groups: HashMap<String, Vec<String>> = HashMap::new();

            for record in &csv_data.records {
                let id = record.get(id_column).unwrap();
                let empty_string = String::new();
                let rel_value = record.get(rel_column).unwrap_or(&empty_string);

                if !rel_value.is_empty() {
                    groups
                        .entry(rel_value.to_string())
                        .or_insert_with(Vec::new)
                        .push(id.clone());
                }
            }

            // Create edges within each group
            for (rel_value, node_ids) in groups {
                for i in 0..node_ids.len() {
                    for j in (i + 1)..node_ids.len() {
                        let source_id = &node_ids[i];
                        let target_id = &node_ids[j];

                        if let (Some(&source_idx), Some(&target_idx)) =
                            (self.node_map.get(source_id), self.node_map.get(target_id))
                        {
                            // Check if edge already exists
                            let edge_exists = self
                                .graph
                                .neighbors(source_idx)
                                .any(|neighbor| neighbor == target_idx);

                            if !edge_exists {
                                let edge_data = GraphEdge {
                                    id: Uuid::new_v4().to_string(),
                                    label: format!("{}: {}", rel_column, rel_value),
                                    weight: 1.0,
                                    color: "#cccccc".to_string(),
                                };

                                let edge_index =
                                    self.graph
                                        .add_edge(source_idx, target_idx, edge_data.clone());
                                self.edge_data.insert(edge_index, edge_data);
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    fn generate_color_for_node(id: &str) -> String {
        // Simple hash-based color generation
        let hash = id
            .chars()
            .fold(0u32, |acc, c| acc.wrapping_mul(31).wrapping_add(c as u32));
        let hue = (hash % 360) as f32;
        format!("hsl({}, 70%, 60%)", hue)
    }

    /// Convert internal graph to serializable format
    pub fn to_graph_data(&self, csv_filename: &str, columns_used: &[String]) -> GraphData {
        let nodes: Vec<GraphNode> = self.node_data.values().cloned().collect();

        let edges: Vec<GraphEdgeWithNodes> = self
            .graph
            .edge_indices()
            .filter_map(|edge_idx| {
                let (source_idx, target_idx) = self.graph.edge_endpoints(edge_idx)?;
                let edge_data = self.edge_data.get(&edge_idx)?;
                let source_node = self.node_data.get(&source_idx)?;
                let target_node = self.node_data.get(&target_idx)?;

                Some(GraphEdgeWithNodes {
                    id: edge_data.id.clone(),
                    source: source_node.id.clone(),
                    target: target_node.id.clone(),
                    label: edge_data.label.clone(),
                    weight: edge_data.weight,
                    color: edge_data.color.clone(),
                })
            })
            .collect();

        let metadata = GraphMetadata {
            filename: csv_filename.to_string(),
            node_count: nodes.len(),
            edge_count: edges.len(),
            graph_type: "Relationship Graph".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            columns_used: columns_used.to_vec(),
        };

        GraphData {
            nodes,
            edges,
            metadata,
        }
    }

    /// Add a new node to the graph
    #[allow(dead_code)]
    pub fn add_node(&mut self, node: GraphNode) -> Result<()> {
        if self.node_map.contains_key(&node.id) {
            return Err(GraphError::GraphOperationError {
                message: format!("Node with ID '{}' already exists", node.id),
            });
        }

        let node_index = self.graph.add_node(node.clone());
        self.node_map.insert(node.id.clone(), node_index);
        self.node_data.insert(node_index, node);
        Ok(())
    }

    /// Remove a node from the graph
    #[allow(dead_code)]
    pub fn remove_node(&mut self, node_id: &str) -> Result<()> {
        let node_index =
            self.node_map
                .remove(node_id)
                .ok_or_else(|| GraphError::GraphOperationError {
                    message: format!("Node with ID '{}' not found", node_id),
                })?;

        self.graph.remove_node(node_index);
        Ok(())
    }

    /// Add an edge between two nodes
    #[allow(dead_code)]
    pub fn add_edge(&mut self, source_id: &str, target_id: &str, edge: GraphEdge) -> Result<()> {
        let source_idx =
            self.node_map
                .get(source_id)
                .ok_or_else(|| GraphError::GraphOperationError {
                    message: format!("Source node '{}' not found", source_id),
                })?;

        let target_idx =
            self.node_map
                .get(target_id)
                .ok_or_else(|| GraphError::GraphOperationError {
                    message: format!("Target node '{}' not found", target_id),
                })?;

        let edge_index = self.graph.add_edge(*source_idx, *target_idx, edge.clone());
        self.edge_data.insert(edge_index, edge);
        Ok(())
    }
}

impl Default for GraphBuilder {
    fn default() -> Self {
        Self::new()
    }
}

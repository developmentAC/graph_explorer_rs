use petgraph::algo::dijkstra;
use serde::{Deserialize, Serialize};

use crate::errors::{GraphError, Result};
use crate::graph::{GraphBuilder, GraphNode};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathResult {
    pub path: Vec<String>,
    pub distance: f32,
    pub node_details: Vec<GraphNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphStats {
    pub node_count: usize,
    pub edge_count: usize,
    pub connected_components: usize,
    pub average_degree: f32,
    pub density: f32,
    pub diameter: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeAnalysis {
    pub node_id: String,
    pub degree: usize,
    pub clustering_coefficient: f32,
    pub centrality: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub analysis_type: String,
    pub timestamp: String,
    pub data: serde_json::Value,
    pub summary: String,
}

pub struct GraphAnalyzer;

impl GraphAnalyzer {
    /// Find shortest path between two nodes
    pub fn shortest_path(
        builder: &GraphBuilder,
        source_id: &str,
        target_id: &str,
    ) -> Result<PathResult> {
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

        // Use Dijkstra's algorithm with unit weights
        let distances = dijkstra(&builder.graph, *source_idx, Some(*target_idx), |_| 1.0);

        let distance =
            distances
                .get(target_idx)
                .ok_or_else(|| GraphError::GraphOperationError {
                    message: "No path found between nodes".to_string(),
                })?;

        // Reconstruct path (simplified - in real implementation you'd track predecessors)
        let path = Self::reconstruct_path(builder, *source_idx, *target_idx)?;
        let node_details = Self::get_path_node_details(builder, &path)?;

        Ok(PathResult {
            path,
            distance: *distance,
            node_details,
        })
    }

    /// Get basic graph statistics
    pub fn graph_statistics(builder: &GraphBuilder) -> GraphStats {
        let node_count = builder.graph.node_count();
        let edge_count = builder.graph.edge_count();

        let average_degree = if node_count > 0 {
            (2.0 * edge_count as f32) / node_count as f32
        } else {
            0.0
        };

        let max_possible_edges = if node_count > 1 {
            node_count * (node_count - 1) / 2
        } else {
            0
        };

        let density = if max_possible_edges > 0 {
            edge_count as f32 / max_possible_edges as f32
        } else {
            0.0
        };

        // Count connected components (simplified)
        let connected_components = Self::count_connected_components(builder);

        GraphStats {
            node_count,
            edge_count,
            connected_components,
            average_degree,
            density,
            diameter: None, // Would require all-pairs shortest path
        }
    }

    /// Analyze individual node properties
    #[allow(dead_code)]
    pub fn node_analysis(builder: &GraphBuilder, node_id: &str) -> Result<NodeAnalysis> {
        let node_idx =
            builder
                .node_map
                .get(node_id)
                .ok_or_else(|| GraphError::GraphOperationError {
                    message: format!("Node '{}' not found", node_id),
                })?;

        let neighbors: Vec<_> = builder.graph.neighbors(*node_idx).collect();
        let degree = neighbors.len();

        // Simple centrality measure (degree centrality)
        let centrality = if builder.graph.node_count() > 1 {
            degree as f32 / (builder.graph.node_count() - 1) as f32
        } else {
            0.0
        };

        // Simplified clustering coefficient
        let clustering_coefficient = Self::calculate_clustering_coefficient(builder, *node_idx);

        Ok(NodeAnalysis {
            node_id: node_id.to_string(),
            degree,
            clustering_coefficient,
            centrality,
        })
    }

    /// Export adjacency matrix
    pub fn adjacency_matrix(builder: &GraphBuilder) -> Result<Vec<Vec<f32>>> {
        let node_indices: Vec<_> = builder.node_map.values().cloned().collect();
        let mut matrix = vec![vec![0.0; node_indices.len()]; node_indices.len()];

        for (i, &node_i) in node_indices.iter().enumerate() {
            for (j, &node_j) in node_indices.iter().enumerate() {
                if builder.graph.find_edge(node_i, node_j).is_some() {
                    matrix[i][j] = 1.0;
                }
            }
        }

        Ok(matrix)
    }

    /// Create analysis result with metadata
    #[allow(dead_code)]
    pub fn create_analysis_result(
        analysis_type: &str,
        data: serde_json::Value,
        summary: &str,
    ) -> AnalysisResult {
        AnalysisResult {
            analysis_type: analysis_type.to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            data,
            summary: summary.to_string(),
        }
    }

    // Helper methods
    fn reconstruct_path(
        builder: &GraphBuilder,
        source_idx: petgraph::graph::NodeIndex,
        target_idx: petgraph::graph::NodeIndex,
    ) -> Result<Vec<String>> {
        // Simplified path reconstruction - in a full implementation,
        // you'd use a proper pathfinding algorithm that tracks predecessors
        let source_node =
            builder
                .node_data
                .get(&source_idx)
                .ok_or_else(|| GraphError::GraphOperationError {
                    message: "Source node data not found".to_string(),
                })?;
        let target_node =
            builder
                .node_data
                .get(&target_idx)
                .ok_or_else(|| GraphError::GraphOperationError {
                    message: "Target node data not found".to_string(),
                })?;

        Ok(vec![source_node.id.clone(), target_node.id.clone()])
    }

    fn get_path_node_details(builder: &GraphBuilder, path: &[String]) -> Result<Vec<GraphNode>> {
        let mut details = Vec::new();

        for node_id in path {
            if let Some(node_idx) = builder.node_map.get(node_id) {
                if let Some(node) = builder.node_data.get(node_idx) {
                    details.push(node.clone());
                } else {
                    return Err(GraphError::GraphOperationError {
                        message: format!("Node data not found for node {}", node_id),
                    });
                }
            } else {
                return Err(GraphError::GraphOperationError {
                    message: format!("Node {} not found in node map", node_id),
                });
            }
        }

        Ok(details)
    }

    fn count_connected_components(builder: &GraphBuilder) -> usize {
        // Simplified connected components counting using DFS
        let mut visited = std::collections::HashSet::new();
        let mut components = 0;

        for node_idx in builder.graph.node_indices() {
            if !visited.contains(&node_idx) {
                Self::dfs_visit(builder, node_idx, &mut visited);
                components += 1;
            }
        }

        components
    }

    fn dfs_visit(
        builder: &GraphBuilder,
        node_idx: petgraph::graph::NodeIndex,
        visited: &mut std::collections::HashSet<petgraph::graph::NodeIndex>,
    ) {
        visited.insert(node_idx);

        for neighbor in builder.graph.neighbors(node_idx) {
            if !visited.contains(&neighbor) {
                Self::dfs_visit(builder, neighbor, visited);
            }
        }
    }

    #[allow(dead_code)]
    fn calculate_clustering_coefficient(
        builder: &GraphBuilder,
        node_idx: petgraph::graph::NodeIndex,
    ) -> f32 {
        let neighbors: Vec<_> = builder.graph.neighbors(node_idx).collect();
        let degree = neighbors.len();

        if degree < 2 {
            return 0.0;
        }

        let mut edges_between_neighbors = 0;
        for i in 0..neighbors.len() {
            for j in (i + 1)..neighbors.len() {
                if builder
                    .graph
                    .find_edge(neighbors[i], neighbors[j])
                    .is_some()
                {
                    edges_between_neighbors += 1;
                }
            }
        }

        let possible_edges = degree * (degree - 1) / 2;
        if possible_edges > 0 {
            edges_between_neighbors as f32 / possible_edges as f32
        } else {
            0.0
        }
    }
}

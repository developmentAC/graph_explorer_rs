use std::fs;

// use petgraph::algo::ford_fulkerson;
use crate::errors::Result;
use colored::Colorize;

pub struct VisualizationAssets;

impl VisualizationAssets {
    /// Generate all static files for the web interface
    pub async fn generate_static_files() -> Result<()> {
        // Create static directory structure
        fs::create_dir_all("static/js")?;
        fs::create_dir_all("static/css")?;

        // Generate main HTML file
        fs::write("static/index.html", Self::generate_html())?;

        // Generate CSS
        fs::write("static/css/styles.css", Self::generate_css())?;

        // Generate JavaScript
        fs::write("static/js/graph.js", Self::generate_graph_js())?;
        fs::write("static/js/ui.js", Self::generate_ui_js())?;
        fs::write("static/js/physics.js", Self::generate_physics_js())?;

        let msg = format!(
            "\t {}",
            "✅ Static files generated in 'static/' directory"
                .bold()
                .bright_cyan()
        );
        println!("{}", msg);

        // println!("\t ✅ Static visualization files generated");
        Ok(())
    }

    fn generate_html() -> &'static str {
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Graph Explorer</title>
    <link rel="stylesheet" href="css/styles.css">
    <script src="https://d3js.org/d3.v7.min.js"></script>
</head>
<body>
    <div id="app">
        <header>
            <h1>🚀 Graph Explorer</h1>
            <div class="header-controls">
                <input type="file" id="csvUpload" accept=".csv" style="display: none;">
                <button onclick="document.getElementById('csvUpload').click()">📁 Load CSV</button>
                <button id="saveGraph">💾 Save Graph</button>
                <span id="filename" class="filename"></span>
            </div>
        </header>

        <div class="main-container">
            <!-- Collapsible Left Sidebar -->
            <div class="sidebar" id="sidebar">
                <button class="collapse-btn" id="collapseBtn">◀</button>
                
                <!-- File Information Panel -->
                <div class="panel">
                    <h3>📊 Data Info</h3>
                    <div id="dataInfo" class="panel-content">
                        <p>Load a CSV file to begin</p>
                    </div>
                </div>

                <!-- Column Selection Panel -->
                <div class="panel">
                    <h3>🏗️ Graph Builder</h3>
                    <div id="columnSelection" class="panel-content">
                        <div class="form-group">
                            <label for="idColumn">ID Column:</label>
                            <select id="idColumn"></select>
                        </div>
                        <div class="form-group">
                            <label for="labelColumn">Label Column:</label>
                            <select id="labelColumn"></select>
                        </div>
                        <div class="form-group">
                            <label>Relationship Columns:</label>
                            <div id="relationshipColumns" class="checkbox-group"></div>
                        </div>
                        <button id="buildGraph" disabled>🔄 Build Graph</button>
                    </div>
                </div>

                <!-- Physics Controls Panel -->
                <div class="panel">
                    <h3>⚡ Physics Controls</h3>
                    <div id="physicsControls" class="panel-content">
                        <div class="form-group">
                            <label>
                                <input type="checkbox" id="physicsEnabled" checked> Enable Physics
                            </label>
                        </div>
                        <div class="slider-group">
                            <label for="linkStrength">Link Strength:</label>
                            <input type="range" id="linkStrength" min="0" max="2" step="0.1" value="1">
                            <span class="slider-value">1.0</span>
                        </div>
                        <div class="slider-group">
                            <label for="repulsion">Node Repulsion:</label>
                            <input type="range" id="repulsion" min="10" max="1000" step="10" value="300">
                            <span class="slider-value">300</span>
                        </div>
                        <div class="slider-group">
                            <label for="linkDistance">Link Distance:</label>
                            <input type="range" id="linkDistance" min="10" max="200" step="5" value="80">
                            <span class="slider-value">80</span>
                        </div>
                    </div>
                </div>

                <!-- Graph Analysis Panel -->
                <div class="panel">
                    <h3>🔍 Analysis</h3>
                    <div id="analysisControls" class="panel-content">
                        <div class="form-group">
                            <label for="sourceNode">Source Node:</label>
                            <select id="sourceNode"></select>
                        </div>
                        <div class="form-group">
                            <label for="targetNode">Target Node:</label>
                            <select id="targetNode"></select>
                        </div>
                        <button id="findPath">🔍 Find Shortest Path</button>
                        <button id="showStats">📈 Graph Statistics</button>
                        <button id="exportMatrix">📊 Export Adjacency Matrix</button>
                    </div>
                </div>
            </div>

            <!-- Main Graph Area -->
            <div class="graph-container" id="graphContainer">
                <div class="graph-controls">
                    <button id="zoomIn">🔍+</button>
                    <button id="zoomOut">🔍-</button>
                    <button id="resetView">🎯</button>
                    <button id="toggleNodeLabels">🏷️ Nodes</button>
                    <button id="toggleEdgeLabels">🔗 Edges</button>
                    <button id="exportHTML">📄 Export HTML (Vis.js)</button>
                    <button id="exportHTMLD3">📄 Export HTML (D3.js)</button>
                    <button id="exportPNG">🖼️ Export PNG</button>
                    <select id="layoutType">
                        <option value="force">Force Layout</option>
                        <option value="circular">Circular Layout</option>
                        <option value="hierarchical">Hierarchical Layout</option>
                    </select>
                </div>
                <svg id="graph"></svg>
            </div>
        </div>

        <!-- Results Panel -->
        <div id="resultsPanel" class="results-panel hidden">
            <div class="results-header">
                <h3>📋 Analysis Results</h3>
                <div class="results-actions">
                    <button id="saveResults">💾 Save Results</button>
                    <button id="closeResults">✖️ Close</button>
                </div>
            </div>
            <div id="resultsContent" class="results-content"></div>
        </div>
    </div>

    <script src="js/graph.js"></script>
    <script src="js/ui.js"></script>
    <script src="js/physics.js"></script>
</body>
</html>"#
    }

    fn generate_css() -> &'static str {
        r#"/* Reset and base styles */
* {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
}

body {
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    background: #f5f7fa;
    overflow: hidden;
}

#app {
    height: 100vh;
    display: flex;
    flex-direction: column;
}

/* Header */
header {
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    color: white;
    padding: 1rem 2rem;
    display: flex;
    justify-content: space-between;
    align-items: center;
    box-shadow: 0 2px 10px rgba(0,0,0,0.1);
    z-index: 1000;
}

header h1 {
    font-size: 1.5rem;
    font-weight: 600;
}

.header-controls {
    display: flex;
    align-items: center;
    gap: 1rem;
}

.filename {
    background: rgba(255,255,255,0.2);
    padding: 0.5rem 1rem;
    border-radius: 20px;
    font-size: 0.9rem;
}

/* Main container */
.main-container {
    display: flex;
    flex: 1;
    overflow: hidden;
}

/* Sidebar */
.sidebar {
    width: 300px;
    background: white;
    border-right: 1px solid #e0e6ed;
    overflow-y: auto;
    transition: width 0.3s ease;
    position: relative;
    z-index: 100;
}

.sidebar.collapsed {
    width: 50px;
}

.sidebar.collapsed .panel h3,
.sidebar.collapsed .panel-content {
    display: none;
}

.collapse-btn {
    position: absolute;
    top: 10px;
    right: 10px;
    background: #667eea;
    color: white;
    border: none;
    border-radius: 50%;
    width: 30px;
    height: 30px;
    cursor: pointer;
    z-index: 101;
    transition: transform 0.3s ease;
}

.sidebar.collapsed .collapse-btn {
    transform: rotate(180deg);
}

/* Panels */
.panel {
    border-bottom: 1px solid #e0e6ed;
    margin-bottom: 0;
}

.panel h3 {
    background: #f8f9fc;
    padding: 1rem;
    font-size: 1rem;
    font-weight: 600;
    color: #2d3748;
    border-bottom: 1px solid #e0e6ed;
    cursor: pointer;
}

.panel h3:hover {
    background: #edf2f7;
}

.panel-content {
    padding: 1rem;
}

/* Form elements */
.form-group {
    margin-bottom: 1rem;
}

.form-group label {
    display: block;
    margin-bottom: 0.5rem;
    font-weight: 500;
    color: #4a5568;
    font-size: 0.9rem;
}

select, input[type="range"], input[type="checkbox"] {
    width: 100%;
}

select {
    padding: 0.5rem;
    border: 1px solid #cbd5e0;
    border-radius: 6px;
    background: white;
    font-size: 0.9rem;
}

.checkbox-group {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    max-height: 150px;
    overflow-y: auto;
    border: 1px solid #e0e6ed;
    border-radius: 6px;
    padding: 0.5rem;
    background: #f8f9fc;
}

.checkbox-group label {
    display: flex;
    align-items: center;
    margin-bottom: 0;
    cursor: pointer;
    padding: 0.25rem;
    border-radius: 4px;
}

.checkbox-group label:hover {
    background: #edf2f7;
}

.checkbox-group input[type="checkbox"] {
    width: auto;
    margin-right: 0.5rem;
}

/* Sliders */
.slider-group {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.75rem;
}

.slider-group label {
    margin-bottom: 0;
    min-width: 100px;
    font-size: 0.8rem;
}

.slider-group input[type="range"] {
    flex: 1;
    height: 6px;
    border-radius: 3px;
    background: #e0e6ed;
    outline: none;
}

.slider-value {
    min-width: 40px;
    text-align: right;
    font-size: 0.8rem;
    color: #4a5568;
    font-weight: 500;
}

/* Buttons */
button {
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    color: white;
    border: none;
    padding: 0.75rem 1rem;
    border-radius: 6px;
    cursor: pointer;
    font-weight: 500;
    font-size: 0.9rem;
    transition: all 0.2s ease;
    width: 100%;
}

button:hover {
    transform: translateY(-1px);
    box-shadow: 0 4px 12px rgba(102, 126, 234, 0.3);
}

button:disabled {
    background: #cbd5e0;
    color: #a0aec0;
    cursor: not-allowed;
    transform: none;
    box-shadow: none;
}

/* Graph container */
.graph-container {
    flex: 1;
    position: relative;
    background: white;
}

.graph-controls {
    position: absolute;
    top: 1rem;
    right: 1rem;
    display: flex;
    gap: 0.5rem;
    z-index: 50;
    background: white;
    padding: 0.5rem;
    border-radius: 8px;
    box-shadow: 0 2px 10px rgba(0,0,0,0.1);
}

.graph-controls button,
.graph-controls select {
    width: auto;
    min-width: 40px;
    padding: 0.5rem;
    font-size: 0.8rem;
}

#graph {
    width: 100%;
    height: 100%;
    cursor: grab;
}

#graph:active {
    cursor: grabbing;
}

/* Graph elements */
.node {
    stroke: white;
    stroke-width: 2px;
    cursor: pointer;
    transition: all 0.2s ease;
}

.node:hover {
    stroke-width: 3px;
    r: 12;
}

.node.selected {
    stroke: #ff6b6b;
    stroke-width: 4px;
}

.link {
    stroke: #aaa;
    stroke-width: 1.5px;
}

.link.highlighted {
    stroke: #4caf50;
    stroke-width: 3px;
    animation: pulse 1s ease-in-out infinite;
}

.node-label {
    font-size: 12px;
    font-weight: 600;
    fill: #2d3748;
    text-anchor: middle;
    pointer-events: none;
    user-select: none;
    text-shadow: 1px 1px 2px rgba(255,255,255,0.8);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
}

.edge-label {
    font-size: 10px;
    font-weight: 500;
    fill: #4a5568;
    text-anchor: middle;
    pointer-events: none;
    user-select: none;
    text-shadow: 1px 1px 2px rgba(255,255,255,0.9);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
}

/* Results panel */
.results-panel {
    position: fixed;
    bottom: 0;
    left: 0;
    right: 0;
    background: #e8f5e8;
    border-top: 3px solid #4caf50;
    max-height: 40vh;
    overflow-y: auto;
    z-index: 200;
    transform: translateY(100%);
    transition: transform 0.3s ease;
}

.results-panel:not(.hidden) {
    transform: translateY(0);
}

.results-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1rem 2rem;
    background: #4caf50;
    color: white;
}

.results-header h3 {
    margin: 0;
    font-size: 1.1rem;
}

.results-actions {
    display: flex;
    gap: 0.5rem;
}

.results-actions button {
    width: auto;
    padding: 0.5rem 1rem;
    font-size: 0.8rem;
    background: rgba(255,255,255,0.2);
}

.results-content {
    padding: 1.5rem 2rem;
    background: white;
    border-top: 1px solid #c8e6c9;
}

.results-content pre {
    background: #f5f5f5;
    padding: 1rem;
    border-radius: 6px;
    overflow-x: auto;
    font-family: 'Monaco', 'Consolas', monospace;
    font-size: 0.9rem;
    line-height: 1.4;
}

/* Utility classes */
.hidden {
    display: none;
}

.loading {
    pointer-events: none;
    opacity: 0.6;
}

/* Animations */
@keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.5; }
}

@keyframes fadeIn {
    from { opacity: 0; transform: translateY(10px); }
    to { opacity: 1; transform: translateY(0); }
}

.fade-in {
    animation: fadeIn 0.3s ease;
}

/* Responsive design */
@media (max-width: 768px) {
    .sidebar {
        width: 250px;
    }
    
    .sidebar.collapsed {
        width: 40px;
    }
    
    header {
        padding: 1rem;
    }
    
    .header-controls {
        flex-direction: column;
        gap: 0.5rem;
    }
}

/* Scrollbar styling */
.sidebar::-webkit-scrollbar,
.results-panel::-webkit-scrollbar,
.checkbox-group::-webkit-scrollbar {
    width: 6px;
}

.sidebar::-webkit-scrollbar-track,
.results-panel::-webkit-scrollbar-track,
.checkbox-group::-webkit-scrollbar-track {
    background: #f1f1f1;
}

.sidebar::-webkit-scrollbar-thumb,
.results-panel::-webkit-scrollbar-thumb,
.checkbox-group::-webkit-scrollbar-thumb {
    background: #c1c1c1;
    border-radius: 3px;
}

.sidebar::-webkit-scrollbar-thumb:hover,
.results-panel::-webkit-scrollbar-thumb:hover,
.checkbox-group::-webkit-scrollbar-thumb:hover {
    background: #a8a8a8;
}"#
    }

    fn generate_graph_js() -> &'static str {
        r#"// Graph visualization using D3.js

class GraphVisualization {
    constructor() {
        this.svg = null;
        this.simulation = null;
        this.nodes = [];
        this.links = [];
        this.width = 0;
        this.height = 0;
        this.zoom = null;
        this.selectedNodes = new Set();
        this.showNodeLabels = true;
        this.showEdgeLabels = false;
        
        this.init();
    }

    init() {
        const container = d3.select('#graphContainer');
        const containerNode = container.node();
        this.width = containerNode.clientWidth;
        this.height = containerNode.clientHeight;

        this.svg = d3.select('#graph')
            .attr('width', this.width)
            .attr('height', this.height);

        // Create zoom behavior
        this.zoom = d3.zoom()
            .scaleExtent([0.1, 5])
            .on('zoom', (event) => {
                d3.select('#graphGroup').attr('transform', event.transform);
            });

        this.svg.call(this.zoom);

        // Create main group for graph elements
        this.svg.append('g').attr('id', 'graphGroup');

        // Initialize simulation
        this.simulation = d3.forceSimulation()
            .force('link', d3.forceLink().id(d => d.id))
            .force('charge', d3.forceManyBody().strength(-300))
            .force('center', d3.forceCenter(this.width / 2, this.height / 2))
            .force('collision', d3.forceCollide().radius(15));

        // Handle window resize
        window.addEventListener('resize', () => {
            this.resize();
        });

        console.log('Graph visualization initialized');
    }

    updateGraph(graphData) {
        console.log('Updating graph with data:', graphData);
        
        // Process nodes first to ensure we have all node objects
        this.nodes = graphData.nodes.map(d => ({...d}));
        
        // Create a lookup map for node objects by ID for proper linking
        const nodeMap = new Map(this.nodes.map(d => [d.id, d]));
        
        // Process links and CONVERT string IDs to actual node object references
        this.links = graphData.edges.map(d => ({
            ...d,
            // D3.js force simulation needs object references, not string IDs
            source: nodeMap.get(d.source) || d.source,
            target: nodeMap.get(d.target) || d.target
        }));
        
        console.log('Processed nodes:', this.nodes.length);
        console.log('Processed links with object references:', this.links.length);
        console.log('Sample link after processing:', this.links[0]);

        this.render();
        this.updateNodeSelectors();
        
        // Update filename display
        document.getElementById('filename').textContent = graphData.metadata.filename;
    }

    render() {
        const group = d3.select('#graphGroup');
        
        // Clear existing elements
        group.selectAll('*').remove();

        // Create links
        const link = group.append('g')
            .attr('class', 'links')
            .selectAll('line')
            .data(this.links)
            .enter().append('line')
            .attr('class', 'link')
            .style('stroke', d => d.color)
            .style('stroke-width', d => Math.sqrt(d.weight) * 2);

        // Create edge labels
        const edgeLabels = group.append('g')
            .attr('class', 'edge-labels')
            .selectAll('text')
            .data(this.links)
            .enter().append('text')
            .attr('class', 'edge-label')
            .text(d => d.label)
            .style('display', this.showEdgeLabels ? 'block' : 'none');

        // Create nodes
        const node = group.append('g')
            .attr('class', 'nodes')
            .selectAll('circle')
            .data(this.nodes)
            .enter().append('circle')
            .attr('class', 'node')
            .attr('r', d => d.size)
            .style('fill', d => d.color)
            .call(this.drag())
            .on('click', (event, d) => {
                this.selectNode(d);
            })
            .on('dblclick', (event, d) => {
                this.focusNode(d);
            });

        // Create node labels
        const labels = group.append('g')
            .attr('class', 'node-labels')
            .selectAll('text')
            .data(this.nodes)
            .enter().append('text')
            .attr('class', 'node-label')
            .text(d => d.label)
            .style('display', this.showNodeLabels ? 'block' : 'none');

        // Update simulation
        this.simulation
            .nodes(this.nodes)
            .on('tick', () => {
                link
                    .attr('x1', d => d.source.x)
                    .attr('y1', d => d.source.y)
                    .attr('x2', d => d.target.x)
                    .attr('y2', d => d.target.y);

                // Position edge labels at the midpoint of edges
                edgeLabels
                    .attr('x', d => (d.source.x + d.target.x) / 2)
                    .attr('y', d => (d.source.y + d.target.y) / 2);

                node
                    .attr('cx', d => d.x)
                    .attr('cy', d => d.y);

                labels
                    .attr('x', d => d.x)
                    .attr('y', d => d.y + 4);
            });

        this.simulation.force('link').links(this.links);
        this.simulation.alpha(1).restart();
    }

    drag() {
        return d3.drag()
            .on('start', (event, d) => {
                if (!event.active) this.simulation.alphaTarget(0.3).restart();
                d.fx = d.x;
                d.fy = d.y;
            })
            .on('drag', (event, d) => {
                d.fx = event.x;
                d.fy = event.y;
            })
            .on('end', (event, d) => {
                if (!event.active) this.simulation.alphaTarget(0);
                d.fx = null;
                d.fy = null;
            });
    }

    selectNode(node) {
        // Toggle selection
        if (this.selectedNodes.has(node.id)) {
            this.selectedNodes.delete(node.id);
        } else {
            this.selectedNodes.add(node.id);
        }

        // Update visual selection
        d3.selectAll('.node')
            .classed('selected', d => this.selectedNodes.has(d.id));

        console.log('Selected nodes:', Array.from(this.selectedNodes));
    }

    focusNode(node) {
        const scale = 2;
        const [x, y] = [node.x, node.y];
        
        this.svg.transition()
            .duration(750)
            .call(
                this.zoom.transform,
                d3.zoomIdentity
                    .translate(this.width / 2, this.height / 2)
                    .scale(scale)
                    .translate(-x, -y)
            );
    }

    highlightPath(path) {
        // Reset all highlighting
        d3.selectAll('.link').classed('highlighted', false);
        d3.selectAll('.node').classed('selected', false);

        if (!path || path.length < 2) return;

        // Highlight nodes in path
        const pathNodeIds = new Set(path);
        d3.selectAll('.node')
            .classed('selected', d => pathNodeIds.has(d.id));

        // Highlight edges in path
        for (let i = 0; i < path.length - 1; i++) {
            const sourceId = path[i];
            const targetId = path[i + 1];
            
            d3.selectAll('.link')
                .classed('highlighted', d => 
                    (d.source.id === sourceId && d.target.id === targetId) ||
                    (d.source.id === targetId && d.target.id === sourceId)
                );
        }
    }

    updatePhysics(params) {
        if (this.simulation) {
            this.simulation
                .force('link').strength(params.linkStrength).distance(params.linkDistance)
                .force('charge').strength(-params.repulsion);
            
            this.simulation.alpha(0.3).restart();
        }
    }

    setLayout(layoutType) {
        switch (layoutType) {
            case 'circular':
                this.applyCircularLayout();
                break;
            case 'hierarchical':
                this.applyHierarchicalLayout();
                break;
            default:
                // Force layout is default
                this.simulation.alpha(1).restart();
        }
    }

    applyCircularLayout() {
        const radius = Math.min(this.width, this.height) / 3;
        const angleStep = (2 * Math.PI) / this.nodes.length;
        
        this.nodes.forEach((node, i) => {
            const angle = i * angleStep;
            node.fx = this.width / 2 + radius * Math.cos(angle);
            node.fy = this.height / 2 + radius * Math.sin(angle);
        });
        
        this.simulation.alpha(0.3).restart();
    }

    applyHierarchicalLayout() {
        // Simple hierarchical layout - group by degree
        const nodesByDegree = {};
        this.nodes.forEach(node => {
            const degree = this.links.filter(link => 
                link.source.id === node.id || link.target.id === node.id
            ).length;
            
            if (!nodesByDegree[degree]) nodesByDegree[degree] = [];
            nodesByDegree[degree].push(node);
        });

        let y = 50;
        Object.keys(nodesByDegree).sort((a, b) => b - a).forEach(degree => {
            const nodesAtLevel = nodesByDegree[degree];
            const xStep = this.width / (nodesAtLevel.length + 1);
            
            nodesAtLevel.forEach((node, i) => {
                node.fx = xStep * (i + 1);
                node.fy = y;
            });
            
            y += 100;
        });
        
        this.simulation.alpha(0.3).restart();
    }

    toggleNodeLabels() {
        this.showNodeLabels = !this.showNodeLabels;
        d3.selectAll('.node-label')
            .style('display', this.showNodeLabels ? 'block' : 'none');
    }

    toggleEdgeLabels() {
        this.showEdgeLabels = !this.showEdgeLabels;
        d3.selectAll('.edge-label')
            .style('display', this.showEdgeLabels ? 'block' : 'none');
    }

    toggleLabels() {
        // Legacy method - now toggles both
        this.toggleNodeLabels();
        this.toggleEdgeLabels();
    }

    zoomIn() {
        this.svg.transition().call(this.zoom.scaleBy, 1.5);
    }

    zoomOut() {
        this.svg.transition().call(this.zoom.scaleBy, 1 / 1.5);
    }

    resetView() {
        this.svg.transition().call(this.zoom.transform, d3.zoomIdentity);
    }

    removeSelectedNodes() {
        if (this.selectedNodes.size === 0) return;

        // Remove nodes and associated links
        this.nodes = this.nodes.filter(node => !this.selectedNodes.has(node.id));
        this.links = this.links.filter(link => 
            !this.selectedNodes.has(link.source.id) && !this.selectedNodes.has(link.target.id)
        );

        this.selectedNodes.clear();
        this.render();
        this.updateNodeSelectors();
    }

    updateNodeSelectors() {
        const sourceSelect = document.getElementById('sourceNode');
        const targetSelect = document.getElementById('targetNode');
        
        // Clear existing options
        sourceSelect.innerHTML = '<option value="">Select source node</option>';
        targetSelect.innerHTML = '<option value="">Select target node</option>';
        
        // Add node options
        this.nodes.forEach(node => {
            const option1 = document.createElement('option');
            option1.value = node.id;
            option1.textContent = `${node.label} (${node.id})`;
            sourceSelect.appendChild(option1);
            
            const option2 = document.createElement('option');
            option2.value = node.id;
            option2.textContent = `${node.label} (${node.id})`;
            targetSelect.appendChild(option2);
        });
    }

    resize() {
        const container = d3.select('#graphContainer');
        const containerNode = container.node();
        this.width = containerNode.clientWidth;
        this.height = containerNode.clientHeight;

        this.svg
            .attr('width', this.width)
            .attr('height', this.height);

        this.simulation
            .force('center', d3.forceCenter(this.width / 2, this.height / 2))
            .alpha(0.3)
            .restart();
    }

    exportAsSVG() {
        const svgElement = document.getElementById('graph');
        const serializer = new XMLSerializer();
        const svgString = serializer.serializeToString(svgElement);
        
        const blob = new Blob([svgString], { type: 'image/svg+xml' });
        const url = URL.createObjectURL(blob);
        
        const a = document.createElement('a');
        a.href = url;
        a.download = 'graph.svg';
        a.click();
        
        URL.revokeObjectURL(url);
    }

    async exportAsHTML() {
        try {
            const graphData = {
                nodes: this.nodes,
                links: this.links
            };

            const response = await fetch('/api/export-html', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(graphData)
            });

            if (!response.ok) {
                throw new Error('Failed to generate HTML export');
            }

            const blob = await response.blob();
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = 'graph_vis_interactive.html';
            a.click();
            URL.revokeObjectURL(url);
        } catch (error) {
            console.error('HTML export failed:', error);
            alert('Failed to export HTML (Vis.js): ' + error.message);
        }
    }

    async exportAsHTMLD3() {
        try {
            const graphData = {
                nodes: this.nodes,
                links: this.links
            };

            const response = await fetch('/api/export-html-d3', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(graphData)
            });

            if (!response.ok) {
                throw new Error('Failed to generate D3.js HTML export');
            }

            const blob = await response.blob();
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = 'graph_d3_interactive.html';
            a.click();
            URL.revokeObjectURL(url);
        } catch (error) {
            console.error('D3.js HTML export failed:', error);
            alert('Failed to export HTML (D3.js): ' + error.message);
        }
    }

    async exportAsPNG() {
        try {
            // Create a canvas to render the SVG
            const canvas = document.createElement('canvas');
            const ctx = canvas.getContext('2d');
            
            canvas.width = this.width;
            canvas.height = this.height;
            
            // White background
            ctx.fillStyle = 'white';
            ctx.fillRect(0, 0, canvas.width, canvas.height);
            
            // Get SVG data
            const svgElement = document.getElementById('graph');
            const svgData = new XMLSerializer().serializeToString(svgElement);
            
            // Create image from SVG
            const img = new Image();
            const svgBlob = new Blob([svgData], { type: 'image/svg+xml;charset=utf-8' });
            const url = URL.createObjectURL(svgBlob);
            
            img.onload = () => {
                ctx.drawImage(img, 0, 0);
                
                canvas.toBlob((blob) => {
                    const pngUrl = URL.createObjectURL(blob);
                    const a = document.createElement('a');
                    a.href = pngUrl;
                    a.download = 'graph.png';
                    a.click();
                    URL.revokeObjectURL(pngUrl);
                }, 'image/png');
                
                URL.revokeObjectURL(url);
            };
            
            img.onerror = () => {
                console.error('Failed to convert SVG to PNG');
                alert('PNG export failed. SVG export is available as an alternative.');
                URL.revokeObjectURL(url);
            };
            
            img.src = url;
        } catch (error) {
            console.error('PNG export failed:', error);
            alert('Failed to export PNG: ' + error.message);
        }
    }
}

// Global instance
let graphViz = null;

// Initialize when DOM is loaded
document.addEventListener('DOMContentLoaded', () => {
    graphViz = new GraphVisualization();
    console.log('Graph visualization ready');
});"#
    }

    fn generate_ui_js() -> &'static str {
        r#"// UI Controller for Graph Explorer

class UIController {
    constructor() {
        this.csvData = null;
        this.graphData = null;
        this.init();
    }

    init() {
        this.setupEventListeners();
        this.setupSidebar();
        console.log('UI Controller initialized');
    }

    setupEventListeners() {
        // File upload
        document.getElementById('csvUpload').addEventListener('change', (event) => {
            this.handleFileUpload(event);
        });

        // Graph building
        document.getElementById('buildGraph').addEventListener('click', () => {
            this.buildGraph();
        });

        // Analysis controls
        document.getElementById('findPath').addEventListener('click', () => {
            this.findShortestPath();
        });

        document.getElementById('showStats').addEventListener('click', () => {
            this.showGraphStatistics();
        });

        document.getElementById('exportMatrix').addEventListener('click', () => {
            this.exportAdjacencyMatrix();
        });

        // Graph controls
        document.getElementById('zoomIn').addEventListener('click', () => {
            if (graphViz) graphViz.zoomIn();
        });

        document.getElementById('zoomOut').addEventListener('click', () => {
            if (graphViz) graphViz.zoomOut();
        });

        document.getElementById('resetView').addEventListener('click', () => {
            if (graphViz) graphViz.resetView();
        });

        document.getElementById('toggleNodeLabels').addEventListener('click', () => {
            if (graphViz) graphViz.toggleNodeLabels();
        });

        document.getElementById('toggleEdgeLabels').addEventListener('click', () => {
            if (graphViz) graphViz.toggleEdgeLabels();
        });

        document.getElementById('exportHTML').addEventListener('click', () => {
            if (graphViz) graphViz.exportAsHTML();
        });

        document.getElementById('exportHTMLD3').addEventListener('click', () => {
            if (graphViz) graphViz.exportAsHTMLD3();
        });

        document.getElementById('exportPNG').addEventListener('click', () => {
            if (graphViz) graphViz.exportAsPNG();
        });

        document.getElementById('layoutType').addEventListener('change', (event) => {
            if (graphViz) graphViz.setLayout(event.target.value);
        });

        // Save graph
        document.getElementById('saveGraph').addEventListener('click', () => {
            this.saveGraph();
        });

        // Results panel
        document.getElementById('closeResults').addEventListener('click', () => {
            this.hideResults();
        });

        document.getElementById('saveResults').addEventListener('click', () => {
            this.saveResults();
        });

        // Keyboard shortcuts
        document.addEventListener('keydown', (event) => {
            if (event.key === 'Delete' && graphViz) {
                graphViz.removeSelectedNodes();
            }
        });
    }

    setupSidebar() {
        const collapseBtn = document.getElementById('collapseBtn');
        const sidebar = document.getElementById('sidebar');

        collapseBtn.addEventListener('click', () => {
            sidebar.classList.toggle('collapsed');
        });

        // Make panels collapsible
        document.querySelectorAll('.panel h3').forEach(header => {
            header.addEventListener('click', () => {
                const content = header.nextElementSibling;
                const isVisible = content.style.display !== 'none';
                content.style.display = isVisible ? 'none' : 'block';
            });
        });
    }

    async handleFileUpload(event) {
        const file = event.target.files[0];
        if (!file) return;

        console.log('Loading CSV file:', file.name);
        
        try {
            const formData = new FormData();
            formData.append('csv', file);

            const response = await fetch('/api/upload-csv', {
                method: 'POST',
                body: formData
            });

            if (!response.ok) {
                throw new Error(`HTTP error! status: ${response.status}`);
            }

            this.csvData = await response.json();
            this.displayDataInfo();
            this.setupColumnSelection();
            
            document.getElementById('buildGraph').disabled = false;
            
        } catch (error) {
            console.error('Error loading CSV:', error);
            this.showError('Failed to load CSV file: ' + error.message);
        }
    }

    displayDataInfo() {
        const info = document.getElementById('dataInfo');
        if (!this.csvData) {
            info.innerHTML = '<p>Load a CSV file to begin</p>';
            return;
        }

        info.innerHTML = `
            <div class="data-summary">
                <p><strong>File:</strong> ${this.csvData.filename}</p>
                <p><strong>Rows:</strong> ${this.csvData.records.length}</p>
                <p><strong>Columns:</strong> ${this.csvData.headers.length}</p>
            </div>
            <div class="column-preview">
                <h4>Columns:</h4>
                <ul>
                    ${this.csvData.column_info.map(col => 
                        `<li><strong>${col.name}</strong> (${col.unique_count} unique)</li>`
                    ).join('')}
                </ul>
            </div>
        `;
    }

    setupColumnSelection() {
        if (!this.csvData) return;

        const idColumn = document.getElementById('idColumn');
        const labelColumn = document.getElementById('labelColumn');
        const relationshipColumns = document.getElementById('relationshipColumns');

        // Clear existing options
        idColumn.innerHTML = '<option value="">Select ID column</option>';
        labelColumn.innerHTML = '<option value="">Select label column</option>';
        relationshipColumns.innerHTML = '';

        // Add column options
        this.csvData.headers.forEach(header => {
            const idOption = document.createElement('option');
            idOption.value = header;
            idOption.textContent = header;
            idColumn.appendChild(idOption);

            const labelOption = document.createElement('option');
            labelOption.value = header;
            labelOption.textContent = header;
            labelColumn.appendChild(labelOption);

            // Relationship columns as checkboxes
            const checkboxDiv = document.createElement('label');
            checkboxDiv.innerHTML = `
                <input type="checkbox" name="relationshipColumn" value="${header}">
                ${header}
            `;
            relationshipColumns.appendChild(checkboxDiv);
        });

        // Auto-select common columns
        if (this.csvData.headers.includes('id')) {
            idColumn.value = 'id';
        }
        if (this.csvData.headers.includes('name')) {
            labelColumn.value = 'name';
        }
    }

    async buildGraph() {
        const idColumn = document.getElementById('idColumn').value;
        const labelColumn = document.getElementById('labelColumn').value;
        const relationshipColumns = Array.from(
            document.querySelectorAll('input[name="relationshipColumn"]:checked')
        ).map(cb => cb.value);

        if (!idColumn || !labelColumn) {
            this.showError('Please select both ID and label columns');
            return;
        }

        if (relationshipColumns.length === 0) {
            this.showError('Please select at least one relationship column');
            return;
        }

        console.log('Building graph with:', { idColumn, labelColumn, relationshipColumns });

        try {
            const response = await fetch('/api/build-graph', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({
                    id_column: idColumn,
                    label_column: labelColumn,
                    relationship_columns: relationshipColumns
                })
            });

            if (!response.ok) {
                throw new Error(`HTTP error! status: ${response.status}`);
            }

            this.graphData = await response.json();
            
            if (graphViz) {
                graphViz.updateGraph(this.graphData);
            }
            
            this.showSuccess(`Graph created with ${this.graphData.nodes.length} nodes and ${this.graphData.edges.length} edges`);
            
        } catch (error) {
            console.error('Error building graph:', error);
            this.showError('Failed to build graph: ' + error.message);
        }
    }

    async findShortestPath() {
        const sourceId = document.getElementById('sourceNode').value;
        const targetId = document.getElementById('targetNode').value;

        if (!sourceId || !targetId) {
            this.showError('Please select both source and target nodes');
            return;
        }

        if (sourceId === targetId) {
            this.showError('Source and target nodes must be different');
            return;
        }

        try {
            const response = await fetch('/api/shortest-path', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({
                    source_id: sourceId,
                    target_id: targetId
                })
            });

            if (!response.ok) {
                throw new Error(`HTTP error! status: ${response.status}`);
            }

            const result = await response.json();
            
            // Highlight path in visualization
            if (graphViz) {
                graphViz.highlightPath(result.path);
            }
            
            // Show results
            this.showResults('Shortest Path Analysis', {
                'Path': result.path.join(' → '),
                'Distance': result.distance,
                'Nodes in Path': result.node_details.map(n => `${n.label} (${n.id})`).join(', ')
            });
            
        } catch (error) {
            console.error('Error finding path:', error);
            this.showError('Failed to find path: ' + error.message);
        }
    }

    async showGraphStatistics() {
        try {
            const response = await fetch('/api/graph-stats');
            
            if (!response.ok) {
                throw new Error(`HTTP error! status: ${response.status}`);
            }

            const stats = await response.json();
            
            this.showResults('Graph Statistics', {
                'Total Nodes': stats.node_count,
                'Total Edges': stats.edge_count,
                'Connected Components': stats.connected_components,
                'Average Degree': stats.average_degree.toFixed(2),
                'Graph Density': (stats.density * 100).toFixed(2) + '%',
                'Diameter': stats.diameter || 'Not calculated'
            });
            
        } catch (error) {
            console.error('Error getting statistics:', error);
            this.showError('Failed to get statistics: ' + error.message);
        }
    }

    async exportAdjacencyMatrix() {
        try {
            const response = await fetch('/api/adjacency-matrix');
            
            if (!response.ok) {
                throw new Error(`HTTP error! status: ${response.status}`);
            }

            const matrix = await response.json();
            
            // Convert matrix to CSV format
            let csv = 'Node,' + this.graphData.nodes.map(n => n.id).join(',') + '\n';
            
            matrix.forEach((row, i) => {
                csv += this.graphData.nodes[i].id + ',' + row.join(',') + '\n';
            });
            
            // Download as file
            const blob = new Blob([csv], { type: 'text/csv' });
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = 'adjacency_matrix.csv';
            a.click();
            URL.revokeObjectURL(url);
            
            this.showSuccess('Adjacency matrix exported successfully');
            
        } catch (error) {
            console.error('Error exporting matrix:', error);
            this.showError('Failed to export matrix: ' + error.message);
        }
    }

    async saveGraph() {
        if (!this.graphData) {
            this.showError('No graph data to save');
            return;
        }

        try {
            const response = await fetch('/api/save-graph', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({
                    format: 'json', // Could be made configurable
                    filename: this.csvData?.filename || 'graph'
                })
            });

            if (!response.ok) {
                throw new Error(`HTTP error! status: ${response.status}`);
            }

            const result = await response.json();
            this.showSuccess(`Graph saved to: ${result.filename}`);
            
        } catch (error) {
            console.error('Error saving graph:', error);
            this.showError('Failed to save graph: ' + error.message);
        }
    }

    showResults(title, data) {
        const resultsContent = document.getElementById('resultsContent');
        const resultsPanel = document.getElementById('resultsPanel');

        let html = `<h4>${title}</h4><div class="results-data">`;
        
        if (typeof data === 'object') {
            html += '<ul>';
            Object.entries(data).forEach(([key, value]) => {
                html += `<li><strong>${key}:</strong> ${value}</li>`;
            });
            html += '</ul>';
        } else {
            html += `<pre>${JSON.stringify(data, null, 2)}</pre>`;
        }
        
        html += '</div>';
        resultsContent.innerHTML = html;
        
        resultsPanel.classList.remove('hidden');
    }

    hideResults() {
        document.getElementById('resultsPanel').classList.add('hidden');
    }

    saveResults() {
        const content = document.getElementById('resultsContent').innerText;
        const blob = new Blob([content], { type: 'text/plain' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `analysis_results_${new Date().getTime()}.txt`;
        a.click();
        URL.revokeObjectURL(url);
    }

    showError(message) {
        console.error(message);
        // Simple alert for now - could be enhanced with toast notifications
        alert('Error: ' + message);
    }

    showSuccess(message) {
        console.log(message);
        // Simple alert for now - could be enhanced with toast notifications
        alert('Success: ' + message);
    }
}

// Global instance
let uiController = null;

// Initialize when DOM is loaded
document.addEventListener('DOMContentLoaded', () => {
    uiController = new UIController();
    console.log('UI Controller ready');
});"#
    }

    fn generate_physics_js() -> &'static str {
        r#"// Physics controls for graph simulation

class PhysicsController {
    constructor() {
        this.physicsEnabled = true;
        this.linkStrength = 1.0;
        this.repulsion = 300;
        this.linkDistance = 80;
        
        this.init();
    }

    init() {
        this.setupControls();
        console.log('Physics controller initialized');
    }

    setupControls() {
        // Physics toggle
        const physicsToggle = document.getElementById('physicsEnabled');
        physicsToggle.addEventListener('change', (event) => {
            this.physicsEnabled = event.target.checked;
            this.updatePhysics();
        });

        // Link strength slider
        const linkStrengthSlider = document.getElementById('linkStrength');
        const linkStrengthValue = linkStrengthSlider.nextElementSibling;
        
        linkStrengthSlider.addEventListener('input', (event) => {
            this.linkStrength = parseFloat(event.target.value);
            linkStrengthValue.textContent = this.linkStrength.toFixed(1);
            this.updatePhysics();
        });

        // Repulsion slider
        const repulsionSlider = document.getElementById('repulsion');
        const repulsionValue = repulsionSlider.nextElementSibling;
        
        repulsionSlider.addEventListener('input', (event) => {
            this.repulsion = parseInt(event.target.value);
            repulsionValue.textContent = this.repulsion.toString();
            this.updatePhysics();
        });

        // Link distance slider
        const linkDistanceSlider = document.getElementById('linkDistance');
        const linkDistanceValue = linkDistanceSlider.nextElementSibling;
        
        linkDistanceSlider.addEventListener('input', (event) => {
            this.linkDistance = parseInt(event.target.value);
            linkDistanceValue.textContent = this.linkDistance.toString();
            this.updatePhysics();
        });

        // Initialize slider values
        linkStrengthValue.textContent = this.linkStrength.toFixed(1);
        repulsionValue.textContent = this.repulsion.toString();
        linkDistanceValue.textContent = this.linkDistance.toString();
    }

    updatePhysics() {
        if (graphViz && graphViz.simulation) {
            if (this.physicsEnabled) {
                graphViz.updatePhysics({
                    linkStrength: this.linkStrength,
                    repulsion: this.repulsion,
                    linkDistance: this.linkDistance
                });
            } else {
                // Stop simulation
                graphViz.simulation.stop();
            }
        }
    }

    resetPhysics() {
        this.linkStrength = 1.0;
        this.repulsion = 300;
        this.linkDistance = 80;
        this.physicsEnabled = true;

        // Update UI
        document.getElementById('linkStrength').value = this.linkStrength;
        document.getElementById('repulsion').value = this.repulsion;
        document.getElementById('linkDistance').value = this.linkDistance;
        document.getElementById('physicsEnabled').checked = this.physicsEnabled;

        // Update display values
        document.querySelector('#linkStrength + .slider-value').textContent = this.linkStrength.toFixed(1);
        document.querySelector('#repulsion + .slider-value').textContent = this.repulsion.toString();
        document.querySelector('#linkDistance + .slider-value').textContent = this.linkDistance.toString();

        this.updatePhysics();
    }

    getPhysicsState() {
        return {
            physicsEnabled: this.physicsEnabled,
            linkStrength: this.linkStrength,
            repulsion: this.repulsion,
            linkDistance: this.linkDistance
        };
    }

    setPhysicsState(state) {
        this.physicsEnabled = state.physicsEnabled || true;
        this.linkStrength = state.linkStrength || 1.0;
        this.repulsion = state.repulsion || 300;
        this.linkDistance = state.linkDistance || 80;

        // Update UI controls
        document.getElementById('linkStrength').value = this.linkStrength;
        document.getElementById('repulsion').value = this.repulsion;
        document.getElementById('linkDistance').value = this.linkDistance;
        document.getElementById('physicsEnabled').checked = this.physicsEnabled;

        // Update display values
        document.querySelector('#linkStrength + .slider-value').textContent = this.linkStrength.toFixed(1);
        document.querySelector('#repulsion + .slider-value').textContent = this.repulsion.toString();
        document.querySelector('#linkDistance + .slider-value').textContent = this.linkDistance.toString();

        this.updatePhysics();
    }
}

// Global instance
let physicsController = null;

// Initialize when DOM is loaded
document.addEventListener('DOMContentLoaded', () => {
    physicsController = new PhysicsController();
    console.log('Physics controller ready');
});"#
    }
}

pub async fn generate_static_files() -> Result<()> {
    VisualizationAssets::generate_static_files().await
}

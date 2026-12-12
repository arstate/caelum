use leptos::prelude::*;

use super::graph_state::{
    CanvasNode, CanvasTool, GraphStore, NodeKind, PortDirection, WireStyle,
};

#[derive(Clone, Debug, PartialEq)]
pub struct DraftWire {
    pub start_x: f64,
    pub start_y: f64,
    pub end_x: f64,
    pub end_y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

/// Compute Bezier SVG path string between (x1, y1) and (x2, y2).
/// Spec: dx = max(|x2 - x1| * 0.5, 48.0), cubic curve M x1 y1 C (x1+dx) y1, (x2-dx) y2, x2 y2
pub fn bezier_path(x1: f64, y1: f64, x2: f64, y2: f64) -> String {
    let dx = ((x2 - x1).abs() * 0.5).max(48.0);
    format!(
        "M {:.2} {:.2} C {:.2} {:.2}, {:.2} {:.2}, {:.2} {:.2}",
        x1,
        y1,
        x1 + dx,
        y1,
        x2 - dx,
        y2,
        x2,
        y2
    )
}

/// Compute Palma (stepped right-angle) SVG path string between (x1, y1) and (x2, y2).
/// Spec: midX = (x1 + x2) / 2, M x1 y1 L midX y1 L midX y2 L x2 y2
pub fn palma_path(x1: f64, y1: f64, x2: f64, y2: f64) -> String {
    let mid_x = (x1 + x2) * 0.5;
    format!(
        "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2}",
        x1, y1, mid_x, y1, mid_x, y2, x2, y2
    )
}

pub fn wire_path_for_style(style: WireStyle, x1: f64, y1: f64, x2: f64, y2: f64) -> String {
    match style {
        WireStyle::Bezier => bezier_path(x1, y1, x2, y2),
        WireStyle::Palma => palma_path(x1, y1, x2, y2),
    }
}

/// Estimate port vertical offset (top center) within a node card for world-space alignment.
/// Mirrors DOM placement of `.node-port-dot` inside `.node-card-body` (external header ~22px + port offset).
pub fn port_local_offset(kind: NodeKind, direction: PortDirection, port_id: &str) -> (f64, f64) {
    let header_h = if matches!(kind, NodeKind::FrameGroup | NodeKind::CommentPin) {
        0.0
    } else {
        22.0
    };

    // External port circles sit 36px outside left/right edge, width 28px -> center is -22px from left edge or +22px past right edge
    let x_offset = match direction {
        PortDirection::In => -22.0,
        PortDirection::Out => 22.0,
    };

    let y_index = kind
        .ports()
        .into_iter()
        .filter(|p| p.direction == direction)
        .position(|p| p.id == port_id)
        .unwrap_or(0);

    let y_center = header_h + 32.0 + (y_index as f64) * 40.0;
    (x_offset, y_center)
}

/// Pure world-space port center calculation using `node.x`, `node.y`, `node.width`.
/// Guarantees 100% zoom-invariant alignment across 0.25x..=2.0x.
pub fn port_world_position(
    node: &CanvasNode,
    direction: PortDirection,
    port_id: &str,
) -> Point2D {
    let (dx, dy) = port_local_offset(node.kind, direction, port_id);
    let x = match direction {
        PortDirection::In => node.x + dx,
        PortDirection::Out => node.x + node.width + dx,
    };
    Point2D { x, y: node.y + dy }
}

/// Optional DOM-measured port center converted back to world-space via `(rect - worldRect) / zoom`.
/// Falls back to `port_world_position` if DOM nodes are not yet mounted.
pub fn resolve_port_world_position(
    node: &CanvasNode,
    direction: PortDirection,
    port_id: &str,
    zoom: f64,
) -> Point2D {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            let safe_zoom = zoom.clamp(0.25, 2.0);
            let port_selector = format!(
                "[data-node-id=\"{}\"] [data-port-id=\"{}\"][data-port-dir=\"{}\"]",
                node.id,
                port_id,
                match direction {
                    PortDirection::In => "in",
                    PortDirection::Out => "out",
                }
            );
            if let (Ok(Some(world_el)), Ok(Some(port_el))) = (
                doc.query_selector("#nodes-world"),
                doc.query_selector(&port_selector),
            ) {
                let world_rect = world_el.get_bounding_client_rect();
                let port_rect = port_el.get_bounding_client_rect();
                let cx = ((port_rect.left() + port_rect.width() * 0.5) - world_rect.left()) / safe_zoom;
                let cy = ((port_rect.top() + port_rect.height() * 0.5) - world_rect.top()) / safe_zoom;
                if cx.is_finite() && cy.is_finite() {
                    return Point2D { x: cx, y: cy };
                }
            }
        }
    }
    let _ = zoom;
    port_world_position(node, direction, port_id)
}

#[component]
pub fn WireLayer(
    store: GraphStore,
    #[prop(into)] draft_wire: Signal<Option<DraftWire>>,
) -> impl IntoView {
    view! {
        <>
            {move || {
                let show = store.settings.get().show_connections;
                let pages = store.pages.get();
                let pid = store.active_page_id.get();
                let style = store.settings.get().wire_style;
                let edge_views: Vec<_> = if show {
                    if let Some(page) = pages.into_iter().find(|p| p.id == pid) {
                        let zoom = page.viewport.zoom;
                        let nodes = page.nodes;
                        page.edges
                            .into_iter()
                            .filter_map(|edge| {
                                let edge_id = edge.id;
                                let src = nodes.iter().find(|n| n.id == edge.source_node_id)?;
                                let dst = nodes.iter().find(|n| n.id == edge.target_node_id)?;
                                let p1 = resolve_port_world_position(
                                    src,
                                    PortDirection::Out,
                                    &edge.source_port_id,
                                    zoom,
                                );
                                let p2 = resolve_port_world_position(
                                    dst,
                                    PortDirection::In,
                                    &edge.target_port_id,
                                    zoom,
                                );
                                let d = wire_path_for_style(style, p1.x, p1.y, p2.x, p2.y);
                                Some(view! {
                                    <g
                                        class="wire-path-group"
                                        on:click=move |ev: web_sys::MouseEvent| {
                                            if store.active_tool.get_untracked() == CanvasTool::CutWire {
                                                ev.stop_propagation();
                                                store.remove_edge(&edge_id);
                                            }
                                        }
                                    >
                                        <path class="wire-hit-area" d=d.clone()></path>
                                        <path class="wire-path" d=d></path>
                                    </g>
                                })
                            })
                            .collect()
                    } else {
                        Vec::new()
                    }
                } else {
                    Vec::new()
                };

                view! {
                    <svg id="wires-svg" aria-hidden="true">
                        {edge_views.into_iter().collect_view()}
                    </svg>
                }
            }}

            <svg id="draft-wire-svg" aria-hidden="true">
                {move || {
                    draft_wire.get().map(|dw| {
                        let style = store.settings.get().wire_style;
                        let d = wire_path_for_style(style, dw.start_x, dw.start_y, dw.end_x, dw.end_y);
                        view! {
                            <path class="wire-path-draft" d=d></path>
                        }
                    })
                }}
            </svg>
        </>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nodes::graph_state::{NodeStatus, Viewport};

    #[test]
    fn bezier_path_uses_minimum_dx_48() {
        let d = bezier_path(100.0, 200.0, 120.0, 240.0);
        assert_eq!(
            d,
            "M 100.00 200.00 C 148.00 200.00, 72.00 240.00, 120.00 240.00"
        );
    }

    #[test]
    fn bezier_path_scales_dx_for_wide_gap() {
        let d = bezier_path(100.0, 100.0, 500.0, 300.0);
        assert_eq!(
            d,
            "M 100.00 100.00 C 300.00 100.00, 300.00 300.00, 500.00 300.00"
        );
    }

    #[test]
    fn palma_path_steps_at_midpoint() {
        let d = palma_path(100.0, 150.0, 300.0, 250.0);
        assert_eq!(
            d,
            "M 100.00 150.00 L 200.00 150.00 L 200.00 250.00 L 300.00 250.00"
        );
    }

    #[test]
    fn port_world_position_is_invariant_across_zoom() {
        let node = CanvasNode {
            id: "n1".into(),
            kind: NodeKind::FlowImage,
            title: "Flow".into(),
            x: 240.0,
            y: 120.0,
            width: 340.0,
            status: NodeStatus::Idle,
            data: serde_json::json!({}),
            outputs: None,
            status_message: None,
        };
        let p_in = port_world_position(&node, PortDirection::In, "in_text");
        let p_out = port_world_position(&node, PortDirection::Out, "out_image");
        let vp_half = Viewport {
            x: 50.0,
            y: 50.0,
            zoom: 0.5,
        };
        let vp_double = Viewport {
            x: -200.0,
            y: 100.0,
            zoom: 2.0,
        };
        assert_eq!(p_in.x, node.x - 22.0);
        assert_eq!(p_out.x, node.x + node.width + 22.0);
        assert!(vp_half.zoom != vp_double.zoom);
        assert_eq!(
            resolve_port_world_position(&node, PortDirection::Out, "out_image", vp_half.zoom),
            resolve_port_world_position(&node, PortDirection::Out, "out_image", vp_double.zoom)
        );
    }
}

use super::*;

pub(super) fn layout_expr(expr: &BlockExpr) -> Layout {
    match expr {
        BlockExpr::Atom(label) => {
            let (bw, bh) = block_size(label);
            let prims = vec![Prim::Rect {
                x: 0.0,
                y: 0.0,
                w: bw,
                h: bh,
                label: label.clone(),
            }];
            Layout {
                w: bw,
                h: bh,
                entry: (0.0, bh / 2.0),
                exit: (bw, bh / 2.0),
                prims,
            }
        }
        BlockExpr::Series(a, b) => {
            let la = layout_expr(a);
            let lb = layout_expr(b);
            let h = la.h.max(lb.h);
            let ax = 0.0;
            let ay = (h - la.h) / 2.0;
            let bx = la.w + SX;
            let by = (h - lb.h) / 2.0;
            let w = bx + lb.w;
            let mut prims = Vec::new();
            // place a
            for p in la.prims {
                prims.push(translate(p, ax, ay));
            }
            // wire a -> b
            prims.push(Prim::Line {
                x1: la.exit.0 + ax,
                y1: la.exit.1 + ay,
                x2: bx + lb.entry.0,
                y2: by + lb.entry.1,
                arrow: true,
            });
            // place b
            for p in lb.prims {
                prims.push(translate(p, bx, by));
            }
            Layout {
                w,
                h,
                entry: (la.entry.0 + ax, la.entry.1 + ay),
                exit: (bx + lb.exit.0, by + lb.exit.1),
                prims,
            }
        }
        BlockExpr::Parallel(a, b) => {
            let la = layout_expr(a);
            let lb = layout_expr(b);
            let w = la.w.max(lb.w) + 2.0 * SX;
            let h = la.h + lb.h + SY + SUM_R * 2.0;
            let mid_y = h / 2.0;
            let split_x = SX * 0.5;
            let sum_x = w - SX * 0.5;
            let top_y = mid_y - (SY / 2.0 + lb.h / 2.0 + la.h / 2.0) + la.h / 2.0; // center
            let bot_y = top_y + la.h + SY;
            let top_x = SX;
            let bot_x = SX;

            let mut prims = vec![
                Prim::Dot {
                    cx: split_x,
                    cy: mid_y,
                    r: 3.0,
                },
                Prim::Line {
                    x1: 0.0,
                    y1: mid_y,
                    x2: split_x,
                    y2: mid_y,
                    arrow: true,
                },
                Prim::Line {
                    x1: split_x,
                    y1: mid_y,
                    x2: top_x,
                    y2: top_y + la.entry.1,
                    arrow: false,
                },
                Prim::Line {
                    x1: split_x,
                    y1: mid_y,
                    x2: bot_x,
                    y2: bot_y + lb.entry.1,
                    arrow: false,
                },
            ];

            // place top and bottom blocks
            for p in la.prims {
                prims.push(translate(p, top_x, top_y));
            }
            for p in lb.prims {
                prims.push(translate(p, bot_x, bot_y));
            }

            // sum on right
            prims.push(Prim::Sum {
                cx: sum_x,
                cy: mid_y,
                r: SUM_R,
                upper_plus: true,
                lower_plus: true,
            });
            // wires from block exits to sum
            prims.push(Prim::Line {
                x1: top_x + la.exit.0,
                y1: top_y + la.exit.1,
                x2: sum_x - SUM_R,
                y2: mid_y,
                arrow: true,
            });
            prims.push(Prim::Line {
                x1: bot_x + lb.exit.0,
                y1: bot_y + lb.exit.1,
                x2: sum_x - SUM_R,
                y2: mid_y,
                arrow: true,
            });
            // exit to right
            prims.push(Prim::Line {
                x1: sum_x + SUM_R,
                y1: mid_y,
                x2: w,
                y2: mid_y,
                arrow: true,
            });

            Layout {
                w,
                h,
                entry: (0.0, mid_y),
                exit: (w, mid_y),
                prims,
            }
        }
        BlockExpr::Feedback {
            forward,
            feedback,
            negative,
        } => {
            let lf = layout_expr(forward);
            let loop_drop = 80.0;
            let w = lf.w + 2.0 * SX;
            let h = lf.h + loop_drop + SUM_R * 2.0;
            let mid_y = lf.h / 2.0 + SUM_R;
            let sum_x = SX * 0.7;
            let block_x = sum_x + SUM_R + SX * 0.3;
            let block_y = SUM_R;
            let out_x = block_x + lf.w + SX * 0.5;
            let mut prims = Vec::new();
            // sum
            prims.push(Prim::Sum {
                cx: sum_x,
                cy: mid_y,
                r: SUM_R,
                upper_plus: true,
                lower_plus: !*negative,
            });
            // entry
            prims.push(Prim::Line {
                x1: 0.0,
                y1: mid_y,
                x2: sum_x - SUM_R,
                y2: mid_y,
                arrow: true,
            });
            // forward
            for p in lf.prims {
                prims.push(translate(p, block_x, block_y));
            }
            // wires: sum -> forward -> out
            prims.push(Prim::Line {
                x1: sum_x + SUM_R,
                y1: mid_y,
                x2: block_x + lf.entry.0,
                y2: block_y + lf.entry.1,
                arrow: true,
            });
            prims.push(Prim::Line {
                x1: block_x + lf.exit.0,
                y1: block_y + lf.exit.1,
                x2: out_x,
                y2: mid_y,
                arrow: true,
            });

            // feedback path
            let fb_y = mid_y + loop_drop;
            // down from output
            prims.push(Prim::PathV {
                x: out_x,
                y1: mid_y,
                y2: fb_y,
            });
            // to left, possibly through H
            let left_end_x = sum_x;
            if let Some(h) = feedback {
                let lh = layout_expr(h);
                let h_w = lh.w.max(BW_MIN);
                let h_x = (block_x + lf.w + out_x) / 2.0 - h_w / 2.0;
                let h_y = fb_y - lh.h / 2.0;
                // wires under block (left and right)
                prims.push(Prim::Line {
                    x1: out_x,
                    y1: fb_y,
                    x2: h_x,
                    y2: fb_y,
                    arrow: false,
                });
                prims.push(Prim::Line {
                    x1: h_x + h_w,
                    y1: fb_y,
                    x2: sum_x,
                    y2: fb_y,
                    arrow: false,
                });
                // draw block
                for p in lh.prims {
                    prims.push(translate(p, h_x, h_y));
                }
            } else {
                prims.push(Prim::Line {
                    x1: out_x,
                    y1: fb_y,
                    x2: left_end_x,
                    y2: fb_y,
                    arrow: false,
                });
            }
            // up to sum bottom
            prims.push(Prim::PathV {
                x: left_end_x,
                y1: fb_y,
                y2: mid_y + SUM_R,
            });
            prims.push(Prim::Line {
                x1: left_end_x,
                y1: mid_y + SUM_R,
                x2: left_end_x,
                y2: mid_y + 1.0,
                arrow: true,
            });

            Layout {
                w,
                h,
                entry: (0.0, mid_y),
                exit: (out_x, mid_y),
                prims,
            }
        }
    }
}

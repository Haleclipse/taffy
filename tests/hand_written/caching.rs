#[cfg(test)]
mod caching {
    use taffy::prelude::*;
    use taffy_test_helpers::{new_test_tree, test_measure_function, TestNodeContext};

    const NODE_CONTEXT: TestNodeContext = TestNodeContext::fixed(50.0, 50.0);

    #[test]
    fn measure_count_flexbox() {
        let mut taffy = new_test_tree();

        let leaf = taffy.new_leaf_with_context(Style::default(), NODE_CONTEXT).unwrap();

        let mut node = taffy.new_with_children(Style::DEFAULT, &[leaf]).unwrap();
        for _ in 0..100 {
            node = taffy.new_with_children(Style::DEFAULT, &[node]).unwrap();
        }

        taffy.compute_layout_with_measure(node, Size::MAX_CONTENT, test_measure_function).unwrap();

        assert_eq!(taffy.get_node_context_mut(leaf).unwrap().count, 7);
    }

    #[test]
    #[cfg(feature = "grid")]
    fn measure_count_grid() {
        let mut taffy = new_test_tree();

        let style = || Style { display: Display::Grid, ..Default::default() };
        let leaf = taffy.new_leaf_with_context(style(), NODE_CONTEXT).unwrap();

        let mut node = taffy.new_with_children(Style::DEFAULT, &[leaf]).unwrap();
        for _ in 0..100 {
            node = taffy.new_with_children(Style::DEFAULT, &[node]).unwrap();
        }

        taffy.compute_layout_with_measure(node, Size::MAX_CONTENT, test_measure_function).unwrap();
        assert_eq!(taffy.get_node_context_mut(leaf).unwrap().count, 7);
    }

    /// Regression test for the unsound cache reuse fixed by #911.
    ///
    /// A `ComputeSize` result produced under a MinContent width constraint
    /// over a measure-func subtree can be *self-inconsistent*: the cached
    /// width is the subtree's min-content width (held open by an unbreakable
    /// child), while the cached height was computed with the text child
    /// wrapped at its own, much smaller, min-content width. No real layout
    /// at that width produces that height.
    ///
    /// Prior to #911 the cache lookup allowed a query whose known dimension
    /// merely *equaled the cached result size* to reuse such an entry while
    /// skipping the available-space comparison entirely. The final-pass
    /// query (known.width = resolved width) then reused the poisoned height,
    /// inflating an auto-height flex container far beyond its laid-out
    /// children (observed in the wild as thousands of phantom blank rows in
    /// a TUI transcript containing CJK text, whose min-content width is a
    /// single 2-column character).
    ///
    /// Tree (row width 100 → col width 100%):
    /// - "wide" leaf: unbreakable, 100 wide, 10 tall.
    /// - text leaf: six Ahem chars separated by soft-wrap opportunities —
    ///   max-content width 60, min-content width 10; wraps to 6 lines
    ///   (height 60) at min-content width, 1 line (height 10) at width 100.
    ///
    /// Correct height of `col` at its resolved width of 100: 10 + 10 = 20.
    /// With the poisoned reuse it was 10 + 60 = 70.
    #[test]
    fn min_content_probe_result_is_not_reused_for_definite_width_query() {
        use taffy_test_helpers::WritingMode;

        let mut taffy = new_test_tree();

        let wide = taffy.new_leaf_with_context(Style::default(), TestNodeContext::fixed(100.0, 10.0)).unwrap();
        let text = taffy
            .new_leaf_with_context(
                Style::default(),
                TestNodeContext::ahem_text("X\u{200B}X\u{200B}X\u{200B}X\u{200B}X\u{200B}X".to_string(), WritingMode::Horizontal),
            )
            .unwrap();

        let col = taffy
            .new_with_children(
                Style {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    size: Size { width: percent(1.0), height: auto() },
                    ..Default::default()
                },
                &[wide, text],
            )
            .unwrap();

        let root = taffy
            .new_with_children(
                Style {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    size: Size { width: Dimension::from_length(100.0), height: auto() },
                    ..Default::default()
                },
                &[col],
            )
            .unwrap();

        taffy.compute_layout_with_measure(root, Size::MAX_CONTENT, test_measure_function).unwrap();

        assert_eq!(taffy.layout(col).unwrap().size.width, 100.0);
        assert_eq!(taffy.layout(col).unwrap().size.height, 20.0);
        assert_eq!(taffy.layout(root).unwrap().size.height, 20.0);
    }
}

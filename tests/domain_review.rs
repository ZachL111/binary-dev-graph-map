use binary_dev_graph_map::domain_review::{review_lane, review_score, DomainCase};

#[test]
fn domain_review_case_is_stable() {
    let case = DomainCase { signal: 78, slack: 35, drag: 22, confidence: 50 };
    assert_eq!(review_score(case), 175);
    assert_eq!(review_lane(case), "ship");
}

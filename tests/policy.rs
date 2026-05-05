use binary_dev_graph_map::{classify, score, Signal};
#[test]
fn fixture_decisions() {
    let signal = Signal { demand: 72, capacity: 80, latency: 16, risk: 14, weight: 9 };
    assert_eq!(score(signal), 167);
    assert_eq!(classify(signal), "accept");
    let signal = Signal { demand: 89, capacity: 79, latency: 11, risk: 23, weight: 6 };
    assert_eq!(score(signal), 150);
    assert_eq!(classify(signal), "review");
    let signal = Signal { demand: 81, capacity: 70, latency: 26, risk: 14, weight: 7 };
    assert_eq!(score(signal), 145);
    assert_eq!(classify(signal), "review");
}

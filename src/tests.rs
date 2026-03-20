use test::Bencher;

use crate::{JsonParser, Value};

const LARGE_TEST: &str = include_str!("../test_large.json");
const SMALL_TEST: &str = include_str!("../test_small.json");

#[bench]
fn json(b: &mut Bencher) {
    b.iter(|| {
        let mut parser = JsonParser::new(LARGE_TEST);
        parser.parse().unwrap();
    });
}

#[bench]
fn json_small(b: &mut Bencher) {
    b.iter(|| {
        (0..10000).fold((), |_, _| {
            let mut parser = JsonParser::new(SMALL_TEST);
            parser.parse().unwrap();
        })
    });
}

#[test]
fn general_test() {
    let mut parser = JsonParser::new(SMALL_TEST);
    dbg!(Value::from_node_type(parser.parse().unwrap()).unwrap());
}

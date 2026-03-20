use test::Bencher;

use crate::{JsonParser, Value};

fn large_test_content() -> String {
    std::fs::read_to_string("./test_large.json").unwrap()
}

fn small_test_content() -> String {
    std::fs::read_to_string("./test_small.json").unwrap()
}

#[bench]
fn json(b: &mut Bencher) {
    let content = large_test_content();
    b.iter(|| {
        let mut parser = JsonParser::new(&content);
        parser.parse().unwrap();
    });
}

#[bench]
fn json_small(b: &mut Bencher) {
    let content = small_test_content();
    b.iter(|| {
        (0..10000).fold((), |_, _| {
            let mut parser = JsonParser::new(&content);
            parser.parse().unwrap();
        })
    });
}

#[test]
fn general_test() {
    let content = small_test_content();
    let mut parser = JsonParser::new(&content);
    dbg!(Value::from_node_type(parser.parse().unwrap()).unwrap());
}

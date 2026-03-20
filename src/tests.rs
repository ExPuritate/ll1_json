use test::Bencher;

use crate::JsonParser;

#[bench]
fn json(b: &mut Bencher) {
    b.iter(|| {
        let mut parser = JsonParser::new(include_str!("../test_large.json"));
        parser.parse().unwrap();
    });
}

#[bench]
fn json_small(b: &mut Bencher) {
    b.iter(|| {
        (0..10000).fold((), |_, _| {
            let mut parser = JsonParser::new(include_str!("../test_small.json"));
            parser.parse().unwrap();
        })
    });
}

#[test]
fn general_test() {
    let mut parser = JsonParser::new(
        r##"{
    "a":"b"
}"##,
    );
    dbg!(parser.parse().unwrap());
}

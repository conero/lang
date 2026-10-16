pub mod algos;

fn main() {
    huffman_test_case();
}

fn huffman_test_case() {
    let input = "ACBTCCACCBTABBFJ".to_string();
    let huffman_test = algos::huffman::HuffmamCode::new(input.clone());
    let output = huffman_test.encode();
    println!("huffman测试编码：{} -》 {}", input, output);
}

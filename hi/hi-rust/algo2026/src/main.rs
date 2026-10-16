pub mod algos;

fn main() {
    huffman_test_case();
}

fn huffman_test_case() {
    let input = "ACBTCCACCBTABBFJ".to_string();
    let huffman_test = algos::huffman::HuffmamCode::new(input.clone());
    let (output, rate_tb) = huffman_test.encode_with();
    println!("huffman测试编码：{} -》 {}", input, output);

    // 解码测试
    let huffman_decode = algos::huffman::HuffmamCode::new(output.clone());
    let decode_str = huffman_decode.decode(rate_tb);
    println!("huffman测试解码：{} -》 {}", output, decode_str);
    println!("测试验证：{}", input.eq(&decode_str));

    // 中文测试
    //let input = "中文混合数据测试".to_string(); // 中文测试无效
    let input = "aabjkoboboj".to_string();
    let huffman_test = algos::huffman::HuffmamCode::new(input.clone());
    let (output, rate_tb) = huffman_test.encode_with();
    println!("huffman测试编码：{} -》 {}", input, output);

    // 解码测试
    let huffman_decode = algos::huffman::HuffmamCode::new(output.clone());
    let decode_str = huffman_decode.decode(rate_tb);
    println!("huffman测试解码：{} -》 {}", output, decode_str);
    println!("测试验证：{}", input.eq(&decode_str));
}

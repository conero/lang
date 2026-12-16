use cli::cmd::{Cmd, CmdRunOs};

pub mod action;
pub mod algos;

fn main() {
    let mut app = Cmd::new();
    app.empty(|_args| {
        println!("rust 版本算法测试程序");
        println!();
        println!("支持命令：");
        println!("huffman       测试霍夫曼编码");
        println!("arr           数组数据结构测试");
        println!("      --count [10000]   默认生产1W个数据的大数组");
        println!("      --max [100]      默认最大随机数");
    });
    app.register("huffman", |_args| {
        println!("huffman测试");
        huffman_test_case();
    });
    app.register("arr", action::arr::action_arr);
    app.run();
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

use cli::args::Args;

pub fn action_arr(args: &Args) {
    let count = args.get_value_i32(vec!["count"]);
    let count = if count < 1 { 10000 } else { count };
    let max = args.get_value_i32(vec!["max"]);
    let max = if max < 1 { 100 } else { max };
    println!("正在生成长度为: {} 的数组", count);
    let mut max_arr = vec![0; count as usize];
    for i in 0..count {
        let y: i32 = rand::random_range(0..=max);
        max_arr[i as usize] = y;
    }
    println!("数组生成完成");
}

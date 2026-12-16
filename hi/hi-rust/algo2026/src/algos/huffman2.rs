use std::collections::HashMap;
use std::fmt;

/// 霍夫曼编码是由美国计算机科学家 大卫·霍夫曼（David A. Huffman） 在 1952 年提出的一种前缀编码（Prefix Code），用于无损数据压缩。
///
/// 实际传输时，通常会把码表或频率表一起发给接收方
///
/// 参考：
/// 1. [哈夫曼编码HuffmanCoding原理详解](https://www.cnblogs.com/littlehb/p/16707494.html)
/// 2. [干货！程序员必备——哈夫曼编码](https://zhuanlan.zhihu.com/p/117599375)
/// 2. [霍夫曼编码：数据压缩的核心算法详解（附图解 + 代码）](https://juejin.cn/post/7561280655222915118)
pub struct HuffmamCode {
    // 原始字符串
    raw_string: String,
}

impl HuffmamCode {
    pub fn new(raw_string: String) -> Self {
        HuffmamCode { raw_string }
    }

    pub fn encode_with(self) -> (String, HashMap<u8, String>) {
        let input_raw = self.raw_string.clone();
        // 获取元素统计值
        let mut byte_count = HashMap::new();
        for v_byte in input_raw.bytes() {
            println!("{}", v_byte);
            let mut count = 0;
            if byte_count.contains_key(&v_byte) {
                count = *byte_count.get(&v_byte).unwrap();
            }
            count += 1;
            byte_count.insert(v_byte, count);
        }

        // 对 map 进行排序
        // 1. 转为 Vec<(u8, i32)>
        let mut vec: Vec<(u8, i32)> = byte_count.into_iter().collect();
        // 2. 按 value 升序排序
        vec.sort_by(|a, b| a.1.cmp(&b.1));
        // 3. 遍历结果
        let mut hfm_top: Option<HuffmamTreeNode> = None;
        let mut hfm_left: Option<HuffmamTreeNode> = None;
        let mut hfm_right: Option<HuffmamTreeNode> = None;
        for (k, v) in &vec {
            println!("key={}, value={}", k, v);
            let pure_leaf = HuffmamTreeNode::Value(k.clone(), v.clone());
            if hfm_left.is_none() {
                hfm_left = Some(pure_leaf);
                continue;
            }
            if hfm_right.is_none() {
                hfm_right = Some(pure_leaf);
                continue;
            }

            let v_hfm_top = match hfm_top {
                None => {
                    let v_left = hfm_left.clone().unwrap();
                    let v_right = hfm_right.clone().unwrap();
                    let v_top_value = sum_top_value(&v_left, &v_right);
                    HuffmamTreeNode::Nest(HuffmamTree {
                        left_leaf: Box::new(v_left),
                        right_leaf: Box::new(v_right),
                        top_value: v_top_value,
                        level: 0,
                    })
                }
                Some(v) => v,
            };
            let v_top_value = v_hfm_top.get_value() + v;
            let v_level = v_hfm_top.get_level() + 1;
            hfm_top = if v_top_value < pure_leaf.get_value() {
                Some(HuffmamTreeNode::Nest(HuffmamTree {
                    left_leaf: Box::new(v_hfm_top),
                    right_leaf: Box::new(pure_leaf),
                    top_value: v_top_value,
                    level: v_level,
                }))
            } else {
                Some(HuffmamTreeNode::Nest(HuffmamTree {
                    left_leaf: Box::new(pure_leaf),
                    right_leaf: Box::new(v_hfm_top),
                    top_value: v_top_value,
                    level: v_level,
                }))
            };
        }

        let huffman_tree_option = hfm_top.unwrap().get_huffman_tree();
        if huffman_tree_option.is_none() {
            return ("".to_string(), HashMap::new());
        }
        let huffman_tree: HuffmamTree = huffman_tree_option.unwrap();
        let huffman_char_dick = tree_cover_char_dick(&huffman_tree);
        println!("huffman_char_dick: {:?}", huffman_char_dick);
        println!(
            "huffman_str_dick: {:?}",
            char_dick_to_string(huffman_char_dick.clone())
        );
        println!("huffman_tree: \n{:?}", huffman_tree);

        let mut encode_dick = String::new();
        for v_byte in input_raw.bytes() {
            match huffman_char_dick.get(&v_byte) {
                Some(vf) => {
                    encode_dick += vf.as_str();
                }
                None => {}
            };
        }

        (encode_dick, huffman_char_dick)
    }

    /// 编码
    pub fn encode(self) -> String {
        let (encode_dick, _) = self.encode_with();
        encode_dick
    }

    /// 解码
    pub fn decode(self, rate_tb: HashMap<u8, String>) -> String {
        let sort_rate = sort_by_code_len(&rate_tb);
        println!("sort_rate: {:?}", sort_rate);

        let raw = self.raw_string.clone();
        let mut cover_raw = String::new();
        let mut raw_slice: Option<String> = None;
        for bty in raw.bytes() {
            let str_option = String::from_utf8(vec![bty]);
            if let Err(e) = str_option {
                println!("{}转字符错误，错误信息 :{}", bty, e);
                break;
            }
            let mut v_char = str_option.unwrap();
            if !raw_slice.is_none() {
                v_char = format!("{}{}", raw_slice.clone().unwrap(), v_char);
            }
            //println!("v_char: {}", v_char);

            // 对照值匹配
            let mut is_match = false;
            for rate in &sort_rate {
                if rate.1.eq(&v_char) {
                    match String::from_utf8(vec![rate.0]) {
                        Ok(v_real) => {
                            cover_raw += v_real.as_str();
                        }
                        Err(v_err) => {
                            println!("{} 复原错误，err： {}", rate.0, v_err);
                        }
                    };
                    raw_slice = None;
                    is_match = true;
                    break;
                }
            }
            if is_match {
                continue;
            }
            raw_slice = Some(v_char);
        }

        cover_raw
    }
}

/// 树或子叶
#[derive(Clone)]
pub enum HuffmamTreeNode<T> {
    Nest(HuffmamTree<T>), // 递归树
    Value(T, i32),    // 值, (值，权)
}

impl<T> fmt::Debug for HuffmamTreeNode<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HuffmamTreeNode::Value(v, w) => {
                // 自定义输出：比如把 v 当成字符打印
                //write!(f, "{:?}:{}", v, w)
                write!(f, ":{}", w)
            }
            HuffmamTreeNode::Nest(tree) => {
                // Nest 交给 HuffmamTree 自己的 Debug
                let level = tree.level as usize;
                write!(
                    f,
                    "Tree(\n{}{:?})\n",
                    "  ".to_string().repeat(level + 1),
                    tree
                )
            }
        }
    }
}

impl<T> HuffmamTreeNode<T> {
    /// 获取值
    pub fn get_value(&self) -> i32 {
        match self {
            HuffmamTreeNode::Value(_, value) => value.clone(),
            HuffmamTreeNode::Nest(hfm) => hfm.top_value,
        }
    }

    pub fn get_level(&self) -> i32 {
        match self {
            HuffmamTreeNode::Value(_, value) => 0,
            HuffmamTreeNode::Nest(hfm) => hfm.level,
        }
    }

    pub fn get_huffman_tree(&self) -> Option<HuffmamTree<T>> {
        match self {
            HuffmamTreeNode::Value(_, _) => None,
            HuffmamTreeNode::Nest(hfm) => Some(hfm.clone()),
        }
    }
}

///  霍夫曼树（最优二叉树）
///
///  左树小-0, 右树大-1（二叉树为0或1）
#[derive(Clone)]
pub struct HuffmamTree<T> {
    pub left_leaf: Box<HuffmamTreeNode<T>>,
    pub right_leaf: Box<HuffmamTreeNode<T>>,
    pub top_value: i32,
    pub level: i32,
}

impl<T>  fmt::Debug for HuffmamTree<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "T:{}, L -> {:?}, R -> {:?}",
            self.top_value, self.left_leaf, self.right_leaf
        )
    }
}

/// 左树和右树相加获取顶点值
pub fn sum_top_value(left: &HuffmamTreeNode, right: &HuffmamTreeNode) -> i32 {
    left.get_value() + right.get_value()
}

pub fn tree_cover_char_dick(tree: &HuffmamTree) -> HashMap<u8, String> {
    let mut char_dick = HashMap::new();
    // left leaf
    match &*tree.left_leaf {
        HuffmamTreeNode::Value(v_char, _) => {
            let current_val = if let Some(history) = char_dick.get(v_char) {
                String::from(history)
            } else {
                String::new()
            };
            char_dick.insert(*v_char, current_val + "0");
        }
        HuffmamTreeNode::Nest(child) => {
            //let child_dick = tree_cover_char_dick(&child, Some(char_dick.clone()));
            let child_dick = tree_cover_char_dick(&child);
            for (ck, cv) in child_dick {
                match char_dick.get(&ck) {
                    Some(fv) => {
                        char_dick.insert(ck, format!("0{}{}", fv, cv));
                    }
                    None => {
                        char_dick.insert(ck, format!("0{}", cv));
                    }
                }
            }
        }
    };

    // right leaf
    match &*tree.right_leaf {
        HuffmamTreeNode::Value(v_char, _) => {
            let current_val = if let Some(history) = char_dick.get(v_char) {
                String::from(history)
            } else {
                String::new()
            };
            char_dick.insert(*v_char, current_val + "1");
        }
        HuffmamTreeNode::Nest(child) => {
            //let child_dick = tree_cover_char_dick(&child, Some(char_dick.clone()));
            let child_dick = tree_cover_char_dick(&child);
            for (ck, cv) in child_dick {
                match char_dick.get(&ck) {
                    Some(fv) => {
                        char_dick.insert(ck, format!("1{}{}", fv, cv));
                    }
                    None => {
                        char_dick.insert(ck, format!("1{}", cv));
                    }
                }
            }
        }
    };

    char_dick
}

pub fn char_dick_to_string(char_dick: HashMap<u8, String>) -> HashMap<String, String> {
    let mut str_char = HashMap::new();
    for (k, v) in char_dick {
        let str_option = String::from_utf8(vec![k]);
        if let Err(e) = str_option {
            println!("{}转字符错误，错误信息 :{}", k, e);
            break;
        }

        str_char.insert(str_option.unwrap().to_string(), v);
    }
    str_char
}

pub fn sort_by_code_len(map: &HashMap<u8, String>) -> Vec<(u8, String)> {
    let mut vec: Vec<(u8, String)> = map.iter().map(|(k, v)| (*k, v.clone())).collect();

    // 按 value 的长度升序
    vec.sort_by_key(|(_, v)| v.len());

    vec
}

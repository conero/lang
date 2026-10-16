use std::collections::HashMap;

/// 霍夫曼编码是由美国计算机科学家 大卫·霍夫曼（David A. Huffman） 在 1952 年提出的一种前缀编码（Prefix Code），用于无损数据压缩。
pub struct HuffmamCode {
    // 原始字符串
    raw_string: String,
}

impl HuffmamCode {
    pub fn new(raw_string: String) -> Self {
        HuffmamCode { raw_string }
    }

    /// 编码
    pub fn encode(self) -> String {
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
                    })
                }
                Some(v) => v,
            };
            let v_top_value = v_hfm_top.get_value();
            hfm_top = if v_top_value < pure_leaf.get_value() {
                Some(HuffmamTreeNode::Nest(HuffmamTree {
                    left_leaf: Box::new(v_hfm_top),
                    right_leaf: Box::new(pure_leaf),
                    top_value: v_top_value,
                }))
            } else {
                Some(HuffmamTreeNode::Nest(HuffmamTree {
                    left_leaf: Box::new(pure_leaf),
                    right_leaf: Box::new(v_hfm_top),
                    top_value: v_top_value,
                }))
            };
        }

        let huffman_tree_option = hfm_top.unwrap().get_huffman_tree();
        if huffman_tree_option.is_none() {
            return "".to_string();
        }
        let huffman_tree: HuffmamTree = huffman_tree_option.unwrap();
        let huffman_char_dick = tree_cover_char_dick(&huffman_tree);
        println!("huffman_char_dick: {:?}", huffman_char_dick);
        println!(
            "huffman_str_dick: {:?}",
            char_dick_to_string(huffman_char_dick.clone())
        );
        println!("huffman_tree: {:?}", huffman_tree);

        let mut encode_dick = String::new();
        for v_byte in input_raw.bytes() {
            match huffman_char_dick.get(&v_byte) {
                Some(vf) => {
                    encode_dick += vf.as_str();
                }
                None => {}
            };
        }

        encode_dick
    }

    /// 解码
    pub fn decode(self) -> String {
        "todo".to_string()
    }
}

/// 树或子叶
#[derive(Clone, Debug)]
pub enum HuffmamTreeNode {
    Nest(HuffmamTree), // 递归树
    Value(u8, i32),    // 值, (值，权)
}

impl HuffmamTreeNode {
    /// 获取值
    pub fn get_value(&self) -> i32 {
        match self {
            HuffmamTreeNode::Value(_, value) => value.clone(),
            HuffmamTreeNode::Nest(hfm) => hfm.top_value,
        }
    }

    pub fn get_huffman_tree(&self) -> Option<HuffmamTree> {
        match self {
            HuffmamTreeNode::Value(_, _) => None,
            HuffmamTreeNode::Nest(hfm) => Some(hfm.clone()),
        }
    }
}

///  霍夫曼树（最优二叉树）
///
///  左树小-0, 右树大-1（二叉树为0或1）
#[derive(Clone, Debug)]
pub struct HuffmamTree {
    pub left_leaf: Box<HuffmamTreeNode>,
    pub right_leaf: Box<HuffmamTreeNode>,
    pub top_value: i32,
}

/// 左树和右树相加获取顶点值
pub fn sum_top_value(left: &HuffmamTreeNode, right: &HuffmamTreeNode) -> i32 {
    left.get_value() + right.get_value()
}

pub fn tree_cover_char_dick(tree: &HuffmamTree) -> HashMap<&u8, String> {
    let mut chat_dick = HashMap::new();
    // left leaf
    match &*tree.left_leaf {
        HuffmamTreeNode::Value(v_char, _) => {
            chat_dick.insert(v_char, "0".to_string());
        }
        HuffmamTreeNode::Nest(child) => {
            let child_dick = tree_cover_char_dick(&child);
            for (ck, cv) in child_dick {
                match chat_dick.get(&ck) {
                    Some(fv) => {
                        chat_dick.insert(&ck, String::from(fv) + &*cv);
                    }
                    None => {
                        chat_dick.insert(&ck, cv);
                    }
                }
            }
        }
    };

    // right leaf
    match &*tree.right_leaf {
        HuffmamTreeNode::Value(v_char, _) => {
            chat_dick.insert(v_char, "1".to_string());
        }
        HuffmamTreeNode::Nest(child) => {
            let child_dick = tree_cover_char_dick(&child);
            for (ck, cv) in child_dick {
                match chat_dick.get(&ck) {
                    Some(fv) => {
                        chat_dick.insert(&ck, String::from(fv) + &*cv);
                    }
                    None => {
                        chat_dick.insert(&ck, cv);
                    }
                }
            }
        }
    };

    chat_dick
}

pub fn char_dick_to_string(char_dick: HashMap<&u8, String>) -> HashMap<String, String> {
    let mut str_char = HashMap::new();
    for (k, v) in char_dick {
        let str_option = String::from_utf8(vec![*k]);
        if let Err(e) = str_option {
            println!("{}转字符错误，错误信息 :{}", k, e);
            break;
        }

        str_char.insert(str_option.unwrap().to_string(), v);
    }
    str_char
}

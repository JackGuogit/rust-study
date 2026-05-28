/// 第一阶段：基础语法回顾学习案例
/// 
/// 本文件涵盖：
/// 1. 变量、常量、数据类型（对标 C#）
/// 2. 控制流：if/else, match, loop
/// 3. 函数定义与参数
///
/// 与 C# 对比学习

// ============================================================================
// 1. 变量与常量（对标 C#）
// ============================================================================

/// C# 示例：
/// int age = 25;           // 可变变量
/// const int MAX_AGE = 100; // 常量

fn demonstrate_variables() {
    println!("\n=== 1. 变量与常量 ===");

    // Rust 的可变变量：需要显式使用 mut 关键字
    // C# 默认可变，Rust 默认不可变 - 这是重要差异！
    let mut age = 25;
    println!("初始年龄: {}", age);
    
    age = 26;  // 修改可变变量
    println!("修改后年龄: {}", age);

    // Rust 的不可变变量（默认）
    let name = "张三";
    println!("姓名: {}", name);
    // name = "李四";  // ❌ 编译错误：不能修改不可变变量

    // Rust 的常量：在编译期间计算，必须注明类型
    const MAX_AGE: i32 = 100;  // 对标 C# const
    println!("最大年龄常量: {}", MAX_AGE);

    // 变量遮蔽 (Shadowing) - Rust 独有特性
    // 可以重新声明同名变量，改变其类型或值
    let age = 25;           // 类型：i32
    println!("整数年龄: {}", age);
    
    let age = "25岁";       // 同名变量，但类型改为 &str
    println!("字符串年龄: {}", age);
    // 这在 C# 中是不允许的！

    // 静态生命周期的字符串 (String literal)
    let greeting: &str = "Hello, Rust!";
    println!("问候: {}", greeting);
}

// ============================================================================
// 2. 数据类型（对标 C#）
// ============================================================================

fn demonstrate_data_types() {
    println!("\n=== 2. 数据类型 ===");

    // 整数类型
    let int32_val: i32 = 42;           // 对标 C# int
    let uint32_val: u32 = 100;         // 对标 C# uint
    let int64_val: i64 = 9999999999;   // 对标 C# long
    let small_int: i8 = 127;           // 对标 C# sbyte
    
    println!("i32: {}, u32: {}, i64: {}, i8: {}", 
        int32_val, uint32_val, int64_val, small_int);

    // 浮点数类型
    let pi: f32 = 3.14;      // 对标 C# float
    let pi64: f64 = 3.14159; // 对标 C# double，也是默认浮点类型
    println!("f32: {}, f64: {}", pi, pi64);

    // 布尔类型
    let is_active: bool = true;  // 对标 C# bool
    println!("是否活跃: {}", is_active);

    // 字符类型
    let character: char = 'A';    // 对标 C# char，但占 4 字节（支持 Unicode）
    let emoji: char = '😀';       // Rust 原生支持 Unicode
    println!("字符: {}, 表情: {}", character, emoji);

    // 字符串类型 - 这在 C# 中更简单
    let string_literal = "字符串常量";           // &str，栈上的不可变引用
    let string_owned = String::from("动态字符串"); // String，堆上的可变字符串
    
    println!("字符串常量: {}", string_literal);
    println!("动态字符串: {}", string_owned);

    // 元组 (Tuple) - 类似 C# 的 ValueTuple
    let person: (String, i32, f64) = (
        String::from("张三"),
        30,
        175.5
    );
    println!("元组: ({}, {}, {})", person.0, person.1, person.2);

    // 解构元组
    let (name, age, height) = person;
    println!("解构后: 名字={}, 年龄={}, 身高={}", name, age, height);

    // 数组 - 固定长度
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];  // 对标 C# int[]
    println!("数组: {:?}", numbers);
    println!("第一个元素: {}", numbers[0]);

    // 向量 (Vector) - 动态大小的数组
    let mut vec: Vec<i32> = vec![10, 20, 30];  // 对标 C# List<int>
    println!("向量: {:?}", vec);
    vec.push(40);
    println!("推入元素后: {:?}", vec);

    // 类型推导
    let inferred_int = 42;      // 编译器推导为 i32
    let inferred_float = 3.14;  // 编译器推导为 f64
    println!("类型推导 - 整数: {}, 浮点: {}", inferred_int, inferred_float);
}

// ============================================================================
// 3. 控制流：if/else
// ============================================================================

fn demonstrate_if_else(score: i32) {
    println!("\n=== 3. 控制流：if/else ===");

    // 基础 if/else - 与 C# 相似
    if score >= 90 {
        println!("等级: A");
    } else if score >= 80 {
        println!("等级: B");
    } else if score >= 70 {
        println!("等级: C");
    } else {
        println!("等级: F");
    }

    // if 作为表达式（重要！）
    // 在 C# 中需要用三元运算符，Rust 可以直接用 if
    let level = if score >= 90 {
        "优秀"
    } else if score >= 70 {
        "及格"
    } else {
        "不及格"
    };
    
    println!("评价: {}", level);

    // if 与变量结合
    let grade = if score > 80 { 'A' } else { 'B' };
    println!("等级: {}", grade);

    // 使用条件时无需括号（可选）
    if score > 100 {
        println!("分数超出范围！");
    } else if score < 0 {
        println!("分数不能为负！");
    }
}

// ============================================================================
// 4. 控制流：match（强大的模式匹配）
// ============================================================================

#[derive(Debug)]
enum HttpStatus {
    Ok,           // 200
    NotFound,     // 404
    ServerError,  // 500
}

fn demonstrate_match() {
    println!("\n=== 4. 控制流：match ===");

    let status = HttpStatus::Ok;

    // 基础 match - 类似 C# 的 switch，但更强大
    // 重要：必须处理所有情况，或使用 _ 通配符
    match status {
        HttpStatus::Ok => println!("✓ 请求成功"),
        HttpStatus::NotFound => println!("✗ 页面未找到"),
        HttpStatus::ServerError => println!("✗ 服务器错误"),
    }

    // match 作为表达式
    let message = match status {
        HttpStatus::Ok => "一切正常",
        HttpStatus::NotFound => "资源不存在",
        HttpStatus::ServerError => "服务器故障",
    };
    println!("状态信息: {}", message);

    // 匹配数值范围
    let age = 25;
    match age {
        0..=2 => println!("婴幼儿"),
        3..=12 => println!("儿童"),
        13..=19 => println!("青少年"),
        20..=59 => println!("成人"),
        _ => println!("老年人"),  // _ 是通配符，匹配其他所有情况
    }

    // 匹配元组
    let point = (1, 2);
    match point {
        (0, 0) => println!("原点"),
        (x, 0) => println!("x 轴上，x = {}", x),
        (0, y) => println!("y 轴上，y = {}", y),
        (x, y) => println!("一般点: ({}, {})", x, y),
    }

    // if let - 简化单个 match 的情况
    let config_value = Some(3);
    if let Some(value) = config_value {
        println!("配置值存在: {}", value);
    }
}

// ============================================================================
// 5. 控制流：循环
// ============================================================================

fn demonstrate_loops() {
    println!("\n=== 5. 控制流：循环 ===");

    // loop - 无限循环，必须手动 break
    let mut counter = 0;
    loop {
        counter += 1;
        if counter == 3 {
            break;  // 退出循环
        }
        println!("loop 计数: {}", counter);
    }

    // loop 作为表达式，break 时返回值
    let result = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2;  // break 返回值
        }
    };
    println!("loop 返回值: {}", result);

    // while 循环
    let mut n = 1;
    while n <= 3 {
        println!("while 循环: {}", n);
        n += 1;
    }

    // for 循环（对标 C# foreach）
    let numbers = vec![10, 20, 30, 40];
    for num in &numbers {  // & 创建引用，避免所有权转移
        println!("for 循环: {}", num);
    }

    // for 循环与范围
    for i in 1..=5 {  // 1..=5 表示闭区间 [1, 5]
        println!("范围循环: {}", i);
    }

    // for 循环与索引
    for (index, value) in numbers.iter().enumerate() {
        println!("索引 {} 的值: {}", index, value);
    }

    // continue 和 break
    for i in 1..=5 {
        if i == 2 {
            continue;  // 跳过此次迭代
        }
        if i == 4 {
            break;     // 退出循环
        }
        println!("循环控制: {}", i);
    }
}

// ============================================================================
// 6. 函数定义与参数
// ============================================================================

// 带参数和返回值的函数
fn add(a: i32, b: i32) -> i32 {
    a + b  // 表达式返回（无分号）
}

// 没有返回值的函数（返回 unit 类型 ()）
fn greet(name: &str) {
    println!("你好, {}！", name);
}

// 多个参数
fn calculate(x: i32, y: i32, operation: &str) -> i32 {
    match operation {
        "add" => x + y,
        "sub" => x - y,
        "mul" => x * y,
        "div" => x / y,
        _ => 0,
    }
}

// 包含块级作用域和表达式的函数
fn complex_calculation(n: i32) -> i32 {
    let doubled = {
        let temp = n * 2;
        temp + 1  // 块的返回值
    };
    
    doubled * 2
}

// 可选参数（使用 Option）
fn greet_optional(name: Option<&str>) {
    match name {
        Some(n) => println!("你好, {}!", n),
        None => println!("你好, 陌生人!"),
    }
}

fn demonstrate_functions() {
    println!("\n=== 6. 函数定义与参数 ===");

    // 调用简单函数
    let sum = add(5, 3);
    println!("5 + 3 = {}", sum);

    // 调用无返回值函数
    greet("张三");

    // 调用多参数函数
    let result = calculate(10, 3, "add");
    println!("计算结果: {}", result);

    // 调用复杂函数
    let value = complex_calculation(5);
    println!("复杂计算结果: {}", value);

    // 函数即表达式
    let num = 10;
    let doubled = if num > 5 { num * 2 } else { num };
    println!("条件表达式结果: {}", doubled);

    // 可选参数
    greet_optional(Some("李四"));
    greet_optional(None);
}

// ============================================================================
// 7. 综合练习：计算器
// ============================================================================

fn calculator_demo() {
    println!("\n=== 综合练习：简单计算器 ===");

    let a = 15;
    let b = 3;
    let operation = "mul";

    // 使用之前定义的函数
    let result = calculate(a, b, operation);
    
    match operation {
        "add" => println!("{} + {} = {}", a, b, result),
        "sub" => println!("{} - {} = {}", a, b, result),
        "mul" => println!("{} × {} = {}", a, b, result),
        "div" => println!("{} ÷ {} = {}", a, b, result),
        _ => println!("未知操作"),
    }

    // 验证结果
    let is_correct = match operation {
        "add" => result == (a + b),
        "sub" => result == (a - b),
        "mul" => result == (a * b),
        "div" => result == (a / b),
        _ => false,
    };

    if is_correct {
        println!("✓ 计算正确");
    } else {
        println!("✗ 计算错误");
    }
}

// ============================================================================
// 8. 与 C# 的对比总结
// ============================================================================

fn print_comparison_summary() {
    println!("\n=== Rust vs C# 对比总结 ===");
    println!("┌─────────────────────┬────────────────────────────────┬──────────────────────────────┐");
    println!("│      概念           │            C#                  │           Rust               │");
    println!("├─────────────────────┼────────────────────────────────┼──────────────────────────────┤");
    println!("│ 变量可变性           │ 默认可变，无法改变               │ 默认不可变，显式 mut 改变     │");
    println!("│ 常量                │ const int x = 10;              │ const X: i32 = 10;          │");
    println!("│ 字符串              │ string（引用类型）              │ &str（栈引用）或 String      │");
    println!("│ 数组                │ int[] arr = [1, 2, 3];         │ [i32; 3] 或 Vec<i32>        │");
    println!("│ 控制流              │ if/else, switch/case           │ if/else, match, loop        │");
    println!("│ 循环                │ for, while, do-while           │ for, while, loop            │");
    println!("│ 函数返回            │ return 关键字                    │ 表达式自动返回（可无分号）   │");
    println!("│ 模式匹配            │ 仅 switch（有限）               │ match（强大的模式匹配）      │");
    println!("│ 错误处理            │ try/catch/finally              │ Result<T, E> + ?           │");
    println!("│ Null 处理           │ 常见的 null 引用异常            │ Option<T>（强制显式处理）   │");
    println!("│ 类型安全            │ 运行时检查 + null 异常          │ 编译时检查 + 完全类型安全    │");
    println!("└─────────────────────┴────────────────────────────────┴──────────────────────────────┘");
}

// ============================================================================
// 主函数：运行所有示例
// ============================================================================

pub fn run_basics_demo() {
    println!("╔═══════════════════════════════════════════════════════════╗");
    println!("║      Rust 基础语法回顾 - 第一阶段学习案例              ║");
    println!("╚═══════════════════════════════════════════════════════════╝");

    demonstrate_variables();
    demonstrate_data_types();
    demonstrate_if_else(85);
    demonstrate_match();
    demonstrate_loops();
    demonstrate_functions();
    calculator_demo();
    print_comparison_summary();

    println!("\n✓ 所有基础语法示例演示完毕！");
}

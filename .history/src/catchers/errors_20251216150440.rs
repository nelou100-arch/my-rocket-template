// errors模块
// 该模块包含了处理各种HTTP错误的函数

// 从rocket框架导入必要的类型和宏
// Request: 表示HTTP请求的结构体
// catch: 用于声明错误处理函数的属性宏
use rocket::{Request, catch};
 
// 声明not_found函数为处理404 Not Found错误的函数
// #[catch(404)]属性指定了该函数处理的HTTP错误代码
// pub关键字表示该函数可以被外部模块访问
// 参数req是对Request对象的引用，包含了关于请求的信息
// 返回类型为String，表示返回纯文本响应
#[catch(404)]
pub fn not_found(req: &Request) -> String {
    // 使用format!宏生成错误消息，包含了未找到的URI
    // 返回类似"Sorry, '/unknown-path' was not found."这样的字符串作为响应
    format!("Sorry, '{}' was not found.", req.uri())
}
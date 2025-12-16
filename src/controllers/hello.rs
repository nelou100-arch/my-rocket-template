// hello路由处理模块
// 该模块包含了处理hello相关路由的函数

// 从rocket框架导入get属性宏
// get宏用于声明HTTP GET请求的处理函数
use rocket::get;

// 声明index函数为处理根路径(/)的GET请求的处理函数
// #[get("/")]属性指定了该函数处理的路径和HTTP方法
// pub关键字表示该函数可以被外部模块访问
// 返回类型为String，表示返回纯文本响应
#[get("/")]
pub fn index() -> String {
    // 返回"Hello, Rocket!"字符串作为响应
    "Hello, Rocket!".to_string()
}

// 声明hello_name函数为处理/hello/<name>路径的GET请求的处理函数
// <name>是路径参数，会被解析为String类型并传递给函数
// pub关键字表示该函数可以被外部模块访问
// 返回类型为String，表示返回纯文本响应
#[get("/hello/<name>")]
pub fn hello_name(name: String) -> String {
    // 使用format!宏将传入的name参数插入到响应字符串中
    // 返回类似"Hello, Alice!"这样的字符串作为响应
    format!("Hello, {}!", name)
}
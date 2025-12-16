// 项目主文件入口
// 该文件负责启动Rocket Web服务器并配置路由和错误处理

// 这一行在Rocket 0.5+版本中不再需要，因为Rocket现在使用属性宏而不是全局宏
// 删除这一行：#[macro_use] extern crate rocket;

// 从rocket框架导入必要的宏和函数
// launch: 标记主启动函数的属性宏
// routes: 用于声明路由列表的宏
// catchers: 用于声明错误处理函数列表的宏
use rocket::{launch, routes, catchers};

// 声明项目内部的controllers模块
// controllers模块包含所有处理HTTP请求的路由函数
mod controllers;

// 声明项目内部的catchers模块
// catchers模块包含所有处理HTTP错误的函数
mod catchers;

// 从controllers::hello子模块导入具体的路由处理函数
// index: 处理根路径(/)的请求
// hello_name: 处理/hello/<name>路径的请求
use controllers::hello::{index, hello_name};

// 从catchers::errors子模块导入404错误处理函数
// not_found: 处理404 Not Found错误
use catchers::errors::not_found;

// #[launch]属性标记该函数为Rocket应用的启动点
// Rocket框架会自动调用这个函数来启动服务器
#[launch]
fn rocket() -> _ {
    // 创建并配置Rocket应用实例
    rocket::build()
        // 将路由函数挂载到根路径(/)下
        // 这样，index函数处理http://localhost:8000/
        // hello_name函数处理http://localhost:8000/hello/<name>
        .mount("/", routes![index, hello_name])
        // 注册错误处理函数
        // 这里注册了404错误处理函数not_found
        .register("/", catchers![not_found])
}
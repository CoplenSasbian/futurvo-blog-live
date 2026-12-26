---
title: "C++26 反射能做什么？从命名空间扫描到 HTTP 服务设计"
date: 2026-12-26T01:00:00+08:00
summary: "C++26 可以在编译期遍历命名空间、读取注解和函数参数，能像 Spring 一样扫描整个包吗？我用 CMake 汇总声明，再用 Boost.Asio 写了一个 HTTP 服务，试着把应用启停、路由注册和参数绑定交给框架。"
tags:
  - C++26
  - C++
  - 反射
  - CMake
  - 编程
recommend: 95
cover: /images/cpp26-reflection-annotations/cover.svg
---

C++26 的静态反射能让一段 C++ 代码在编译期间查看另一段代码的声明。比如，给定一个命名空间，可以列出里面有哪些类；给定一个类，可以找出它有哪些成员函数；再选中一个函数，还能读出它的参数类型和注解。

看到命名空间也能遍历，我第一个想到的是 Java 里的 Spring。既然能从一个命名空间找到类，再从类找到方法，能不能也指定一个扫描范围，就让框架把里面的 HTTP 接口都注册好？

我用 Boost.Asio 写了一个叫 `fut` 的 HTTP 服务来试这件事。我希望给框架一个命名空间，它就能找出控制器，知道该在什么时候注册路由，还能在收到请求时把路径和 JSON 请求体转换成函数需要的参数。

## C++26 能从一条函数声明里读出什么

假设我要给一个更新商品的方法标上路径 `/{id}`。先不引入任何 HTTP 库，定义一个叫 `put` 的结构体，用它保存路径：

```cpp
#include <meta>
#include <string_view>

struct put { char path[32]; };

namespace demo {
struct items_controller {
    [[=put{"/{id}"}]]
    void update(long long id);
};
}
```

`[[=put{"/{id}"}]]` 是 C++26 的注解语法。`put` 是我自己定义的类型，`put{"/{id}"}` 构造了一个值，`[[= ... ]]` 把这个值附在 `update` 的声明上。这里用字符数组把路径直接存在对象里。

这个写法和 `[[nodiscard]]` 看起来相似，但含义不同。编译器知道 `nodiscard` 是在提醒调用者别丢掉返回值，却不知道 `put` 和 HTTP 有什么关系。即使没人读取这条注解，`update` 仍然是一个普通的成员函数。

接着上面的代码，试着把参数类型和路径读出来：

```cpp
namespace meta = std::meta;
constexpr auto fn = ^^demo::items_controller::update;
constexpr auto p = meta::parameters_of(fn)[0];
static_assert(meta::type_of(p) == ^^long long);

constexpr auto a = meta::annotations_of(fn)[0];
constexpr auto route = [: meta::constant_of(a) :];
static_assert(std::string_view{route.path} == "/{id}");
```

这里有两个方向相反的操作。`^^` 把程序里的名字变成可以查询的反射值，类型是 `std::meta::info`。`[: ... :]` 叫作拼接（splice），把反射所描述的东西用回 C++ 代码。

以最后三行为例，`annotations_of(fn)` 列出 `update` 的注解。这里明确只有一条，所以直接取第一个。`a` 描述的是注解，不能写 `a.path`。`constant_of(a)` 取得注解所携带常量的反射，拼接以后，`route` 才是那个可以访问 `.path` 的 `put` 对象。

这里的 `constexpr` 变量要求初始值在编译时就能算出来，`static_assert` 则让编译器检查结果。试着把声明里的路径改成 `"/edit"`，保留最后一行不动，编译就会失败。此时我们甚至还没写 `update` 的函数体。

除了读取注解，反射还可以用在这些地方：

| 给定的声明 | 可以查询什么 | 在 HTTP 服务里有什么用 |
| --- | --- | --- |
| 命名空间 | `members_of` 列出直接成员 | 找控制器和子命名空间 |
| 类 | `members_of` 列出成员，`nonstatic_data_members_of` 专门列出非静态数据成员 | 找处理函数，或按字段名填充查询对象 |
| 函数 | `parameters_of`、`return_type_of` 取得参数列表和返回类型的反射 | 生成调用代码，判断结果怎么写入响应 |
| 参数或字段 | `identifier_of`、`type_of` 取得名字和类型 | 把字符串 `"7"` 转成参数需要的 `long long` |

例如，要确认 `demo` 里能不能找到这个类，可以继续写：

```cpp
consteval bool has_controller() {
    auto ctx = meta::access_context::current();
    for (auto m : meta::members_of(^^demo, ctx)) {
        if (m == ^^demo::items_controller) return true;
    }
    return false;
}

static_assert(has_controller());
```

`consteval` 要求这次查询在编译期求值。`ctx` 表示查询时使用的访问上下文。这里用当前上下文；`members_of` 只列出当前一层，遇到 `demo::admin` 这样的子命名空间，要再对它调用一次 `members_of`。

这三段可以顺次放在同一个 `example.cpp` 里。我用 GCC 16.2.0 执行了 `g++ -std=c++26 -freflection -fsyntax-only example.cpp`，不需要链接 HTTP 库。

## 能像 Spring 一样扫描整个包吗？

**不能直接做到。** Spring 的组件扫描可以从指定的基础包出发，在类路径上查找候选组件，再由 Spring MVC 读取控制器上的请求映射。这里既有查找类文件的工作，也有读取类信息的工作。Java 的反射 API 本身也没有一个“列出包里所有类”的通用调用。

C++26 的 `members_of(^^demo, ctx)` 能回答的是：在这次编译的这个位置，`demo` 里有哪些可达的声明？它不会去看构建目标下还有哪些 `.cpp`，也不会等其他目标文件链接进来再查询一次。

我拿两个源文件做了个对照。`ping.cpp` 包含 `ping.hpp`，里面有 `demo::ping_controller` 的类定义。它还提供了一个普通函数 `call_ping()`，内部调用控制器的 `ping()` 并返回 `42`。另一个文件 `scan.cpp` 只写了 `namespace demo {}` 和 `int call_ping();`，用反射数出 `demo` 里的类，再打印调用结果。

两个源文件始终一起编译链接，只改 `scan.cpp` 里的一行 `#include`。这是两次运行的结果：

| `scan.cpp` 的内容 | `call_ping()` 返回值 | 编译期数到的类 |
| --- | ---: | ---: |
| 不包含 `ping.hpp` | 42 | 0 |
| 包含 `ping.hpp` | 42 | 1 |

在这个例子里，每个 `.cpp` 和它包含的头文件经过预处理，各自形成一个翻译单元。编译 `scan.cpp` 时，知道 `call_ping()` 的声明就够了，具体实现可以留给链接器找。反射的查询却必须在这时给出结果。两个文件里都写了 `namespace demo`，并不会让它们在编译时共享全部声明。

这给了我一个办法：**不必让反射去找所有源文件。只要有一个源文件能看到所有准备扫描的声明，就可以从那里开始遍历。**

## 用 CMake 为每个应用生成一个扫描入口

最直接的办法是手写一个 `.cpp`，开头把各个控制器头文件全都 `#include` 进来，最后调用扫描函数。只有一个应用时，这么写就够了。`fut` 把每个应用编译成独立的动态库。每个库都需要同样的扫描入口，只是头文件、根命名空间和 URL 前缀不同，所以我把重复的部分交给了 CMake。

以 `demo` 应用为例，下面是构建配置的一部分。`add_app` 是项目自己定义的 CMake 函数：

```cmake
add_app(demo /api/demo
    demo.hpp
    routes/items.cpp
    routes/nested.cpp
    routes/db.cpp
    # 其余实现文件省略
)
```

`demo.hpp` 是手工维护的总头文件，里面包含 `routes/items.hpp`、`routes/nested.hpp` 和 `routes/db.hpp` 等业务头文件。下面是 `add_app` 生成扫描入口的核心步骤，省略了目标创建和参数检查：

```cmake
set(gen_includes "")
foreach(src IN LISTS ARGN)
    if(NOT src MATCHES "[.](cpp|cxx|cc)$")
        string(APPEND gen_includes "#include <${src}>\n")
    endif()
endforeach()

set(gen "${CMAKE_CURRENT_BINARY_DIR}/fut_export_${name}.cpp")
file(WRITE "${gen}"
    "#include <fut/app_export.hpp>\n"
    "${gen_includes}\n"
    "FUT_EXPORT_APP_NS(FUT_APP_NAME, FUT_APP_PREFIX, ^^${name})\n")
target_sources(${target} PRIVATE "${gen}")
```

这个例子传给 `add_app` 的头文件只有一个，所以 CMake 配置时写出的 `fut_export_demo.cpp` 很短：

```cpp
#include <fut/app_export.hpp>
#include <demo.hpp>

FUT_EXPORT_APP_NS(FUT_APP_NAME, FUT_APP_PREFIX, ^^demo)
```

最后一行是项目的宏。CMake 把应用名和前缀分别定义为 `"demo"` 和 `"/api/demo"`，再把根命名空间的反射 `^^demo` 交给宏。宏负责定义宿主调用的几个入口，其中创建应用的入口会调用 `fut::scan::run<^^demo>(ctx)`。

扫描入口需要看到完整的控制器类定义，才能列出成员。类里的方法只要有带注解的声明就够了，函数体仍留在各自的 `.cpp` 里。这样新增一个控制器文件时，我要维护的是头文件和实现文件清单；在已有控制器里加一个方法，则连清单都不用改。

## 试着写一个只接收业务参数的 HTTP 接口

现在有了扫描入口，接下来要决定框架究竟替业务代码做什么。以更新商品为例，请求里的商品编号在路径上，名称和数量在 JSON 里：

```http
PUT /api/demo/items/7 HTTP/1.1
Host: localhost:8080
Content-Type: application/json
Content-Length: 30

{"name":"widget","quantity":3}
```

我希望处理函数直接收到一个整数和一个 `item`，不用自己切分 URL、解析 JSON，也不用再写一行注册代码。下面是 `fut` 里的声明，只保留这个接口：

```cpp
namespace demo {

struct item {
    long long id{};
    std::string name{};
    int quantity{};
};

struct [[=fut::controller("/items")]] items_controller {
    [[=fut::http_put("/{id}")]]
    asio::awaitable<item> update(
        [[=fut::from_path("id")]] long long id,
        [[=fut::from_body{}]] item in);
};

}
```

这个例子里，`asio` 是 `boost::asio` 的别名，`asio::awaitable<item>` 表示调用方可以用 `co_await` 等待一个 `item` 结果。四处 `[[= ... ]]` 用的都是前面介绍的注解语法，里面的类型和函数由 `fut` 定义。

如果手写这个接口的调用代码，大致要做下面这些事。这里先用伪代码省略错误处理：

```cpp
auto id = parse_integer(match.segment("id"));
auto in = parse_json<item>(request.body);
auto result = co_await controller.update(id, in);
response.dto(result);
```

后面设计扫描器和参数绑定，目标就是从声明里推导出这几行代码。但在把它们放进路由表之前，我还得决定：谁拥有这张表？应用还在初始化时，能让请求进来吗？

## 应用的生命周期为什么分成四个阶段

在 `fut` 里，宿主负责监听端口，按 URL 前缀选择应用。宿主知道 `/api/demo` 归哪个动态库；`PUT /items/{id}` 这样的具体路由，由这个应用自己的路由表管理。

如果应用只有几个纯计算接口，建好表就可以接请求了。加上数据库连接池，事情就不一样了。注册一条路由是同步操作，停止连接池却可能要等异步操作结束。C++ 的构造函数和析构函数不能写成协程，所以我把需要等待的工作单独分了出来。

| 阶段 | 宿主调用的入口 | 应用做什么 |
| --- | --- | --- |
| 加载 `load` | `fut_app_create` | 创建应用状态和路由表，注册路由，构造资源对象 |
| 初始化 `init` | `fut_app_init` | 逐个等待需要异步初始化的资源，成功后宿主才挂载应用 |
| 停用 `deinit` | `fut_app_deinit` | 按收集顺序的逆序执行停用钩子，等待连接池等资源停止 |
| 卸载 `unload` | `fut_app_destroy` | 释放资源对象，销毁应用状态和路由表 |

例如，`demo` 应用里有一个可选的数据库对象：

```cpp
[[=fut::app_resource{}]] inline demo_db* g_db = nullptr;
```

加载时，`app_resource` 调用 `demo_db::create(ctx)`。没配置数据库就返回空指针，其他接口照常使用。有数据库时，`demo_db` 提供了一个需要等待的停止操作：

```cpp
asio::awaitable<void> deinit() {
    co_await connection_pool().async_stop();
}
```

框架用 `requires` 判断资源类型有没有提供对应的异步成员。这个 `demo_db` 有 `deinit()`，没有 `init(ctx)`，所以启动时不用给它写一个空的初始化函数。等 `deinit()` 完成，`unload` 才会删除对象并把指针置空。

关闭应用还有一个先后顺序：**先不再接收新请求，再等已经进入这个应用的请求处理完，最后才停资源、销毁路由表。** 否则一个正在 `co_await` 的处理函数恢复执行时，它用的连接池可能已经被释放了。宿主为此给每个应用记录正在处理的请求数，卸载前先从匹配表移除应用，再等计数归零。

应用资源和请求数据的寿命也不同。这个示例按控制器类型复用一个静态实例，所以不能把当前请求的 `id` 存成控制器成员。两个并发请求会用到同一个对象。这里把 `id` 和 `item` 都做成了函数参数。

## 注解扫描分三层，各自只读需要的信息

最初只考虑路由时，可以在扫描器里直接判断一个类有没有 `controller` 注解。后来还要管理数据库资源、安装异常处理器，照这样写，每加一种功能就要给扫描器加一个分支。

我改成让注解类型自己声明参与哪些阶段。下面只保留继承关系，省略成员实现：

```cpp
struct controller : load_phase<controller> { /* ... */ };

struct app_resource
    : load_phase<app_resource>,
      init_phase<app_resource>,
      deinit_phase<app_resource>,
      unload_phase<app_resource> { /* ... */ };
```

`controller` 只在加载时注册路由，`app_resource` 参与四个阶段。方法上的 `http_put` 和参数上的 `from_path` 都没有这些阶段标记。前者交给控制器读取，后者交给参数绑定代码读取。

### 第一层：从命名空间找到要执行的加载操作

下面是 `scan::run` 的主体。`Ns` 是命名空间的反射值，`ctx` 是运行时的应用上下文，里面能找到应用前缀和路由器。

```cpp
template <meta::info Ns>
void run(fut_ctx* ctx) {
    template for (constexpr meta::info m : std::define_static_array(
        meta::members_of(Ns, meta::access_context::unchecked()))) {
        if constexpr (meta::is_namespace(m))
            run<m>(ctx);
        else
            detail::visit_load<m>(ctx);
    }
}
```

开头查找一个类时用普通 `for` 就够了。这里却要让每个 `m` 都能当模板实参，传给 `run<m>` 或 `visit_load<m>`。`std::define_static_array` 把查询结果保存为具有静态存储期的数组，`template for` 按元素展开循环体，让每次展开都有自己的编译期常量 `m`。`unchecked()` 让框架枚举时不按普通访问权限过滤成员，并不能让其他翻译单元里的声明突然可见。

`visit_load` 用 `annotations_of` 读取声明上的注解，筛出类型继承自 `load_tag` 的那些。`load_phase<T>` 就带有这个标记。对 `items_controller` 来说，取出的注解值是 `controller("/items")`，展开后的调用相当于：

```cpp
constexpr auto c = fut::controller("/items");
c.load<^^demo::items_controller>(ctx);
```

这行代码里有三份信息：`c` 知道类的路径，模板实参告诉它该检查哪个类，`ctx` 告诉它往哪张表注册。通用扫描器到这里就结束了，它不需要知道 PUT 是什么。

### 第二层：从控制器找到方法和路径

`controller::load` 再调用一次 `members_of`。这次传入的是类，所以看到的是成员函数、数据成员等。它只对函数查找 `http_action` 类型的注解。为什么查的是 `http_action`，而声明里写的是 `http_put`？

因为 `http_put` 是一个 `constexpr` 函数，返回值才是注解保存的数据：

```cpp
constexpr http_action http_put(std::string_view path) {
    return {path, static_cast<std::uint8_t>(method::PUT)};
}
```

`http_get`、`http_post` 也返回同一种类型。注册代码只要读取 `http_action` 里的方法和路径，不必为每个 HTTP 动词写一套扫描逻辑。对当前接口，三段路径分别来自：

```text
add_app(demo /api/demo ...)     /api/demo
controller("/items")            /items
http_put("/{id}")               /{id}
                               ─────────────────────────
注册到应用路由表                 PUT /api/demo/items/{id}
```

路由器还需要一个能调用的函数。它不能直接保存 `&items_controller::update` 来统一处理请求，因为有的方法收两个参数，有的方法收三个，返回类型也可能不同。于是每条路由注册的都是一个由类和成员函数共同确定的包装函数：

```cpp
&fut::refl::invoke_member_route<
    ^^demo::items_controller, ^^demo::items_controller::update>
```

从路由器看，所有包装函数都接收同样的三个对象：请求 `request`、路径匹配结果 `path_match` 和待写入的 `response`。从业务函数看，它只接收自己声明的 `long long` 和 `item`。两种签名之间的转换，就是参数绑定。

### 第三层：按函数签名绑定请求参数

假设一个方法有两个 `long long` 参数，一个是路径里的商品编号，一个是查询字符串里的页码。只看类型，框架分不清谁从哪里来。反过来，只知道路径里有一段叫 `id`，也不知道业务代码要的是字符串还是整数。

因此我让**注解决定从哪里取值，参数类型决定如何转换**。`make_arg` 用函数的反射值 `F` 和参数下标 `P` 取得这两份信息。下面截取路径绑定这一支，省略了其他参数来源：

```cpp
constexpr auto p = meta::parameters_of(F)[P];
using Param = [: meta::type_of(p) :];
using Bare = std::remove_cvref_t<Param>;

if constexpr (!meta::annotations_of_with_type(p, ^^fut::from_path).empty()) {
    constexpr auto key = param_key<F, P, fut::from_path>();
    auto text = pm.segment(key);
    if (text.empty()) throw fut::bind_error("missing path parameter");
    return convert_scalar<Bare>(text, key);
}
```

对 `update` 的第一个参数，编译器能确定 `Bare` 是 `long long`，`key` 是 `"id"`。`if constexpr` 为这个参数选中路径取值的代码。等请求到来，路由器用 `/{id}` 匹配 `/7`，`pm.segment("id")` 才读到字符串 `"7"`，随后把它转换成整数。

第二个参数标了 `from_body{}`，类型是 `item`。这一支会检查请求体的 UTF-8 编码，再用 Glaze 把 JSON 读进 `item`。此时得到的对象是 `item{0, "widget", 3}`：请求体里没传 `id`，它保留了默认值。

有了各个参数的取值方式，包装函数就能按参数下标展开调用。下面的 `M` 是成员函数的反射值，`P...` 对本例来说是 `0, 1`：

```cpp
auto value = co_await (self.[: M :])(
    make_arg<M, P>(req, pm, out, form)...);
adapt_into(out, std::move(value));
```

`self.[: M :]` 把反射得到的成员函数放回调用位置。这一次实际调用的效果就是 `co_await self.update(7, item{0, "widget", 3})`。业务函数的实现只有两行：

```cpp
asio::awaitable<item> items_controller::update(long long id, item in) {
    in.id = id;
    co_return in;
}
```

这里用路径里的编号覆盖请求体里的编号，所以即使客户端在 JSON 里另传了一个 `id`，最终也以路径为准。这是业务方法作出的选择，参数绑定只负责把两份输入分别交给它。

`adapt_into` 看到返回的是 `item`，就把它序列化成 JSON。我用项目的应用测试加载了示例动态库，在进程内把上面的 PUT 请求交给路由器，验证了状态码 `200` 和下面三个字段：

```json
{"id":7,"name":"widget","quantity":3}
```

同一套绑定代码还支持几种常用的参数写法：

| 参数声明 | 运行时取值方式 |
| --- | --- |
| `[[=fut::from_query("count")]] int n` | 从 `?count=3` 取出 `3`，转换成整数交给 `n` |
| `[[=fut::from_query{}]] query_in in` | 遍历结构体字段，按字段名匹配查询参数，缺少的字段保留默认值 |
| `[[=fut::from_header("X-Token")]] std::string token` | 读取指定请求头 |
| `[[=fut::from_form{}]] std::string title` | 未指定键名时，用参数名 `title` 找表单字段 |
| `[[=fut::from_file{}]] fut::uploaded_file file` | 从 multipart 表单取名为 `file` 的文件 |
| `const fut::request& req`、`fut::response& out` | 直接传入当前请求或响应，不需要取值注解 |

这里还有一个适合放在编译期做的判断：这个方法究竟需不需要解析表单？例如上传接口同时接收 `title` 和 `file`。框架先用 `parameters_of` 检查有没有 `from_form` 或 `from_file`，确认需要才在收到请求后解析一次表单，两个参数共用这份结果。前面的 PUT 接口只读 JSON，不会执行表单解析。

## 哪些错误能在编译时发现？

把 `update` 的第一个参数改成没有注解的 `long long id`，框架不知道该从哪里取值。`make_arg` 实例化时就会触发 `static_assert`。同样，给一个 `int` 参数标 `from_file` 也会编译失败，因为文件参数必须是 `fut::uploaded_file`。

但如果把 `from_path("id")` 错写成 `from_path("itemId")`，现有实现仍然能编译。框架还没有把注解里的键名和路由模板里的 `{id}` 做静态比对。请求到来后，路径匹配成功，却取不到 `itemId`，绑定代码会抛出 `bind_error`，路由器返回 `400`。如果键名正确、请求却是 `PUT /api/demo/items/abc`，则会在整数转换时失败。

这两种错误对框架设计的意义不同。键名和方法路径都写在声明里，下一步可以在注册模板中提前检查；`abc` 来自客户端，只能等请求到了再验证。

回到最初的包扫描问题，给这个服务再加一个接口时，工作已经分得很清楚：新增头文件，要让 CMake 生成的入口能包含它；新增方法，只要在已有控制器里写好带注解的声明和实现。编译器负责从声明推导调用方式，应用加载时把它登记到路由表，收到请求后才有真正的参数值。

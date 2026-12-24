---
title: C++26 反射实践：用注解扫描生成注册代码
date: 2026-12-24T15:50:00+08:00
summary: C++26 的 std::meta 让注解、类型和成员可以在编译期被读取。本文用几个小例子说明如何把注解变成注册、分发和映射代码，以及如何配合 CMake 生成扫描单元。
tags:
  - C++26
  - C++
  - 反射
  - CMake
  - 编程
draft: true
cover: /images/cpp26-reflection-annotations/cover.svg
---

C++26 的 `std::meta` 让类型、成员和注解可以在编译期被读取、组合，再通过 splice 变成普通 C++ 代码。除了自动生成 `toString` 或序列化代码，它还可以用来做一件更实用的事：**扫描注解，并在编译期生成注册代码**。

下面用几个小例子说明这种写法。代码基于 GCC 16.2 的 `-std=c++26 -freflection` 实验实现；不同编译器的反射接口可能略有差异，但思路是通用的。

## 注解本身是一份编译期数据

注解不一定是宏标记，也可以是一个普通的值类型。例如一个路由注解保存路径和方法：

```cpp
struct http_action {
    text_buf<128> path{};
    std::uint8_t method_val{};
};

constexpr http_action http_get(std::string_view path) {
    return {path, static_cast<std::uint8_t>(method::GET)};
}
```

`text_buf<128>` 是定长字符缓冲区。注解值需要能作为常量表达式使用，所以这里不放 `std::string`、动态分配或运行时副作用。控制器也可以采用同类写法：

```cpp
struct [[=demo::controller("/skills")]] skills_controller {
    [[=demo::http_get("/{id}")]]
    asio::awaitable<skill> get([[=demo::from_path("id")]] long long id);
};
```

这条声明同时带了三层元数据：类上的 `controller`、方法上的 `http_get`、参数上的 `from_path`。它们都只是附加在实体上的值，查询时才需要用反射把它取出来：

```cpp
for (auto a : std::meta::annotations_of(entity))
    if (is_of(a, ^^controller)) // ...
```

可以封装一个通用查询，返回同类型注解的 `meta::info` 列表。它不比较字符串名字，而是比较类型。GCC 16.2 会给 constexpr 函数产生的注解加上 cv 限定，所以比较前统一做 `remove_cvref` 和 `dealias`；否则同一个 `http_action` 可能因为记录成 `const http_action` 而查不到。

取到 `meta::info` 之后，用 `std::meta::constant_of` 恢复注解值：

```cpp
constexpr auto verb = [: std::meta::constant_of(verb_annotations[0]) :];
const std::string_view path = verb.path.view();
```

这一步也解释了为什么注解适合用轻量类型。后面的代码要在模板参数、splice 和 `template for` 里直接使用这个值，越接近字面量和定长缓冲区，越省事。

## 扫描器只认生命周期，不认 HTTP

扫描器可以只做两件事：找带阶段标记的注解，然后把它本身和所附着的实体一起交给处理函数。比如把注解分成 `load_phase`、`init_phase`、`deinit_phase`、`unload_phase` 四个阶段，注解只需继承自己想参与的阶段：

```cpp
struct controller : demo::load_phase<controller> {
    template <std::meta::info Entity>
    void load(demo::ctx* ctx) const;
};
```

扫描器只负责找到注解并调用它：

```cpp
template <meta::info Entity, meta::info Ann>
void call_load(ctx* c) {
    constexpr auto self = [: std::meta::constant_of(Ann) :];
    using Self = std::remove_cvref_t<decltype(self)>;
    static_assert(load_phase<Self>::validate());
    if constexpr (requires { self.template load<Entity>(c); })
        self.template load<Entity>(c);
    else
        self.load(c);
}
```

这里最有用的不是 `annotations_of`，而是三个地方：

- `Entity` 与 `Ann` 都是 `std::meta::info` 模板参数，类型和注解能一路作为常量传下去。
- `template for` 遍历 `define_static_array(phase_annotations<...>())`，每次循环的注解都是常量表达式，可以直接 splice、实例化模板。
- 同一个注解可以有两个入口：需要知道实体就调用 `load<Entity>(ctx)`，不关心实体就调用普通成员 `load(ctx)`。扫描器不用维护两张名单。

`load_phase<Self>` 的 `validate()` 也值得单独看。它用 CRTP 拿到注解的完整类型，通过 `requires` 检查是否有约定形式的 `load`。不能在基类里立刻检查派生类，因为传到基类模板时派生类还没完成；所以验证被推迟到扫描器真正实例化这个注解时做 `static_assert`。这样漏写钩子是一个指到注解类型的编译错误，而不是一条静默失效的注册。

扫描只沿命名空间向下走：遇到命名空间就递归，遇到类、函数、变量等实体就查询它们的注解并交给对应阶段，不继续钻入类的成员。`controller` 自己负责再读类成员，因为只有它知道类的成员里哪些是路由。

这套约定让扫描器与 HTTP 完全解耦。新增日志、定时任务或别的注解，只需要继承对应阶段并实现自己的处理函数，不必修改扫描器，也不必让构建系统多认一个类型名。

## 一个 controller 生成的路由入口

控制器注解处理的是一个类 `Entity`。它的 `load<Entity>` 第二次进入反射：遍历类的成员函数，找每个函数上的 `http_action`，再把应用前缀、控制器路径和方法路径拼起来。

```cpp
template for (constexpr std::meta::info member :
              std::define_static_array(std::meta::members_of(
                  Entity, std::meta::access_context::unchecked()))) {
    if constexpr (std::meta::is_class_member(member) &&
                  std::meta::is_function(member)) {
        template for (constexpr std::meta::info verb_ann :
                      std::define_static_array(ann::of<http_action>(member))) {
            constexpr auto verb = [: std::meta::constant_of(verb_ann) :];
            // ... 拼出 path ...
            rm->add_route(rm->self, method_of(verb), path,
                          &invoke_member_route<Entity, member>);
        }
    }
}
```

这里仍然是两层常量循环：外层是类的成员，内层是某个成员上的 verb 注解。最终压进注册表的不是通用字符串反射器，而是一个由具体类和具体成员实例化出来的函数指针。HTTP 路径匹配、路由表遍历还是运行时的事；被消灭的是“运行时再决定去调哪个成员函数”这一层。

参数绑定也接在同一套元数据上。函数的参数本身是 `meta::info`，可以查询它带的是 `from_body`、`from_query` 还是 `from_path`。没有绑注解就编译错误，不会拖到一次请求里才发现少传了字段。路由生成的 `Entry` 同时也是普通 C++ 函数，调试时能沿着函数模板实例一路找到原方法。

## 错误处理函数不放进映射表

如果把错误处理写成 `map<type_index, std::function>`，注册时收集、请求失败时查表、调用时再做类型擦除，是一套很自然的写法。也可以换一个方向：把所有处理函数的 `const Error&` 参数类型读出来，编译成一个嵌套的 `try`/`catch`。

```cpp
struct [[=demo::error_handlers{}]] app_errors {
    void bad_request(const demo::http::bad_request&, demo::response&) const;
    void not_found(const demo::http::not_found&, const demo::request&,
                   demo::response&) const;
    void unknown(std::exception_ptr, const demo::request&,
                 demo::response&) const;
};
```

它用反射检查每个成员：参数数量是否正确、最后一个是 `response&`、错误参数是否是类类型、是不是从多态异常基类派生；第一个参数是 `std::exception_ptr` 的成员被当成兜底处理器。之后把处理成员列表传给一个模板：

```cpp
template <std::meta::info Entity, std::meta::info Member,
          std::meta::info... Rest>
struct nested;

// 递归：先进入更内层，没被内层捕获就从这里退出
try {
    return nested<Entity, Rest...>::run(ep, req, out);
} catch (const Error& e) {
    call_member<Entity, Member>(e, req, out);
    return true;
}
```

真正麻烦的是把运行时的成员列表变成模板参数包。可以在编译期构造一个反向的下标序列，再用 `std::meta::substitute` 实例化 `nested<Entity, ...>`。最终声明顺序第一的处理函数位于最内层，所以匹配顺序也是先声明先命中；最外层没有命中时，用兜底函数接住 `std::exception_ptr`。

```cpp
constexpr auto dispatcher = std::meta::substitute(
    ^^nested, std::meta::reflect_constant(Entity), /* 反射的成员列表 */);
using Dispatcher = typename[: dispatcher :];
return Dispatcher::run(ep, req, out);
```

注意这里不是“没有任何运行时判断”。`catch` 本身就是运行时按异常类型匹配；变化在于候选处理器、它们的顺序和调用代码都在编译期确定，运行时不用再持有一份 `type_index` 到处理器的表，也不需要为每类异常分配 `std::function`。这是把动态结构换成静态控制流，而不是声称异常处理变成了免费的。

## 同一条注解负载着 SQL 元数据

数据库层也可以把同样的方法用在结构体上。列名、主键、长度、默认值、生成列、索引等约束都做成注解；同一份结构体既是业务数据，也是建表和映射的依据：

```cpp
struct [[=demo::db::table{"skills"}]] skill {
    [[=demo::db::primary_key{}, =demo::db::auto_increment{}]] long long id{};
    [[=demo::db::length{128}]] std::string name{};
    std::optional<std::string> instructions{};
    bool enabled{true};
};
```

列名查找按优先级进行：显式的 `column` 或 `table` 名称先于通用的 `rename`，都没有就把 `snake_case` 后的成员名当作列名。`meta.hpp` 把结果暴露成 `column_meta<skill, I>` 的编译期常量；`sql.hpp` 再把筛选后的成员拼成 `select_sql<skill>`、`insert_sql<skill>` 等定长字符串。固定的 SELECT、INSERT 模板来自类型，不来自运行时字符串拼接。

注解冲突也不等到连数据库才爆炸。`validate_column()` 用一组 `static_assert` 检查：`default_value` 只能用在能表达“未赋值”的 `assign<T>` 字段上，自增列必须是整数主键，`length` 只能加在字符串上，SQL 忽略与建列注解不能同时出现。业务字段声明完，类型系统顺便把 schema 约束检查了。

### 查询对象上为什么会有 `q.age`

也可以考虑过 `User::Age` 这样的静态描述符，但给现有类注入静态成员并不是 `define_aggregate` 的用途。更直接的做法是把生成目标放到查询对象自己的类型里：`select_query<skill>` 继承一个在编译期补全的嵌套聚合 `schema`。

```cpp
template <class E>
struct schema_holder {
    struct schema;
    consteval {
        std::vector<std::meta::info> columns;
        template for (constexpr auto i : std::define_static_array(member_indices<E>())) {
            columns.push_back(std::meta::data_member_spec(
                ^^detail::column_by_info<member_at<E, i>()>,
                {.name = std::meta::identifier_of(member_at<E, i>())}));
        }
        std::meta::define_aggregate(^^schema, columns);
    }
};
```

`define_aggregate` 这里不是在给 `skill` 加成员，而是把 `schema` 补成一个包含多个 `column_by_info<Member>` 字段的聚合类型。`column_by_info` 以成员反射作模板参数，`q.age` 的实际类型因此知道它指的是 `skill` 的哪一个成员。对它使用比较、`like` 就自然生成一个带字段描述的条件，排序时也不用手写列名。

```cpp
demo::db::select_query<skill> q;
q.where(q.name.like("A%")).order_by(q.id, false);
```

这里也混合了静态与动态两部分：`SELECT` 的列清单、固定的表和 `INSERT` 语句来自编译期元数据；运行时的筛选条件仍然生成 `?` 占位，值通过 `field_view` 绑定。编译期反射生成的是 SQL 的骨架，不是绕过参数绑定的捷径。

## 配合 CMake 做扫描

反射扫描只发生在当前翻译单元里，所以构建系统需要负责把带注解的声明放进扫描单元。一个简单做法是用 CMake 生成一个只包含头文件的 `scan.cpp`：

```cmake
set(SCAN_HEADERS
    include/routes.hpp
    include/services.hpp
    include/models.hpp
)

set(SCAN_SOURCE ${CMAKE_CURRENT_BINARY_DIR}/generated/scan.cpp)
file(GENERATE OUTPUT ${SCAN_SOURCE} CONTENT
"#include \"routes.hpp\"\n#include \"services.hpp\"\n#include \"models.hpp\"\n")

add_executable(app_scan ${SCAN_SOURCE})
target_include_directories(app_scan PRIVATE include)
target_compile_options(app_scan PRIVATE -std=c++26 -freflection)
```

然后让扫描单元调用 `consteval` 扫描函数，把结果写成注册表或生成代码。CMake 负责把生成文件加入目标、设置 include 路径和编译选项；C++ 反射负责在编译期读取注解。两者配合后，新增一个带注解的类只需要把它所在头文件加入扫描列表，不需要手写注册表。

如果注解只写在 `.cpp` 里，扫描单元看不到它；因此注解应放在头文件，定义放在 `.cpp`，再由扫描单元统一 include。这个限制不是反射的缺陷，而是 C++ 翻译单元模型的直接结果。

## 反射带来的约束

这套写法能把不少运行时工作挪到编译期，也带来几个要正面处理的限制。

- **扫描只看见当前翻译单元的声明。** 注解放在头文件，定义放在 `.cpp`，由统一入口的头文件把这些声明一起纳入扫描。
- **异步阶段不能直接照搬同步写法。** 当前 GCC 在协程里使用一部分反射操作会失败，所以 `init` 和 `deinit` 可以先在普通函数里收集 `awaitable<void> (*)(ctx*)` 函数指针，再在协程里逐个 `co_await`。`deinit` 还会反向执行，和初始化的顺序相反。
- **模板展开和诊断有成本。** 一个类里有几十个成员和注解，报错堆栈就可能很长。把签名约束集中到清晰的 `static_assert`，比让反射错误从模板深处冒出来必要得多。
- **`std::meta` 不是跨编译器的稳定 ABI。** `annotations_of` 的参数、类型名称、对 cv 的处理都曾随实现变化；封装一层薄薄的 `ann` 和 `reflect` 工具，把编译器差异关在少数头文件里，其余代码才不会到处跟版本打交道。

回头看，这些用法都没有把反射当成自动生成 `toString` 的便利宏。它们共同做的事，是**把一个实体本身携带的元数据变成编译器能生成的普通程序**：注解的数据决定有哪些动作，反射负责找到这些数据，模板负责生成调用路径。运行时留下的是已经绑定好的函数指针、SQL 模板和处理器控制流，而不是一份等待解释的注解表。对尚在实验阶段的 C++26 反射来说，这个边界比语法本身更值得试。

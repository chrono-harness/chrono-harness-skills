# Chrono Skills

作者用 Rust 定义四项独立操作的上限，Verus 验证实际函数和四项声明的一致性。生成器把有序决策表放入 Markdown 模板，检查模式逐字比较安装文件。项目仍要独立核实用户授权、动作名称、自然语言理解和服务实际返回。

```text
作者 -> policy.rs -> 四个操作的上限 -> 严格 Verus 验证
                                         | 失败 -> 保留旧文件
模板 -> 唯一标记 -> 六列决策表 <----------+ 成功
                         | generate -> 原子替换 SKILL.md
                         + check    -> 比对字节，报告漂移
```

从[样例](examples/review)开始。在项目工具环境中运行 `chrono-skills generate examples/review`，再运行 `chrono-skills check examples/review`。成功返回 0，漂移返回 1，输入、验证或读写失败返回 2。只运行可信仓库的策略。

未请求、禁用或已拒绝的操作要跳过。缺授权或服务暂不可用时只暂缓这一项。单次授权遇空结束，持续授权遇空轮转，不能据此增加权限。详见[需求](spec/catalog.zh-CN.json)与[架构说明](README.md)。

在本仓开发时先运行 `mise trust` 和 `mise run harness-setup`，在工作分支提交改动后执行 `mise exec -- chrono-harness check`。参阅[模板工具与证明登记](.chrono-harness/TEMPLATE.zh-CN.md#rust-verus)。

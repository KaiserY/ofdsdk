# Change Log

## 0.3.0

### 兼容性

- 支持 `OFD-A`、CDATA 和合法的十进制及十六进制 XML 字符引用
- 为缺失的 `MaxUnitID`、`Res.BaseLoc` 等字段提供兼容默认值
- ZIP 路径优先精确匹配，未命中时忽略 ASCII 大小写。保存时避免重复写回通过回退读取的条目
- 跳过缺失的 `PublicRes`、`DocumentRes` 和可选部件入口文件。必需文件缺失时报错

### 升级

- `CommonData.page_area` 和 `Provider.provider_name` 改为 `Option`
- `OfdDocType` 新增 `_OfdA`，穷举匹配需补充分支
- 最低 Rust 版本升至 `1.89`。`zip` 升至 `9.9.0`，`quick-xml` 使用 `0.41.0`，其余依赖同步更新

## 0.2.3

### 修复

- 兼容 `Res` 资源表声明的字体/媒体文件未随包携带的情况；缺失的资源 blob 会跳过加载，结构性 part 仍保持必填校验

### 维护

- 补充缺失资源 blob 的包级合成回归测试
- 补充结构性页面 part 仍保持必填校验的回归测试

### 说明

- 缺失资源 blob 不会在保存时被伪造；资源 XML 声明仍按原模型写回
- `OFD.xml`、`Document.xml`、页面内容、签名、附件等结构性 part 缺失时仍返回错误
- 已验证缺失资源样例可以完成包级 round-trip

## 0.2.2

### 修复

- 兼容真实 OFD 页面中 `Layer.ID` 缺失的情况，`page.Layer.id` 现在生成为 `Option<StId>`
- `Layer.ID` 缺失时序列化不会写出伪造 ID，保留原始文档语义

### 维护

- 升级 `quick-xml` 到 `0.41.0`，并切换到新的属性解码 API
- 补充缺失 `Layer.ID` 的 XML 与包级合成回归测试

### 说明

- 文件齐全的包级 round-trip 和解压后 XML 级 round-trip 已通过验证

## 0.2.1

### 修复

- 兼容真实电子行程单样例中 `ImageObject.ID` 使用字母数字值的情况，例如 `999ewm`
- `ImageObject.ID` 仍保持必填校验，缺失时继续返回解析错误

### 性能

- 优化 XML 整数属性解析路径，常见未转义 `u32`/`i32` 属性直接从 bytes 解析

### 说明

- 本版本是兼容性和解析热路径的小幅更新
- `page.ImageObject.ID` 现在按字符串生成，其他 `ST_ID`/`ST_RefID` 字段保持数值类型

## 0.2.0

### 新增

- 增加 OFD 样例包 round-trip 测试，覆盖读取、内存写回、再次读取与 ZIP entry 对比
- 为生成的 schema 类型保留未建模 XML 属性和未建模 XML 子节点
- 为 `parts` 包级读写保留未建模 ZIP entry，减少保存后丢失原包内容的风险
- 增加兼容性规则，支持将已知现实样例中缺失的属性或子节点生成成 `Option`

### 兼容性

- `Annot.Creator`、`Annot.LastModDate`、`CustomTag.NameSpace` 现在按可选属性处理
- `Annot.Appearance` 现在按可选子节点处理，用于兼容缺失批注外观定义的样例
- XML round-trip 对比放宽了部分数值 lexical 表达差异，例如 `3.0` 与 `3`
- 对已知现实样例中与 XSD canonical 顺序不一致的子节点顺序进行测试侧兼容

### 说明

- 本版本重点提升真实 OFD 样例的读写保真度
- 未建模 XML 内容会尽量保留并按原 slot 写回，但 schema 已建模 child 的 canonical 写回顺序仍以生成模型为准
- 未建模 ZIP entry 会随包级保存写回，root-level preservation 的 API 位置后续仍可能继续整理

## 0.1.1

### 新增

- 补充更多 XML 级回归测试，覆盖 `Signature`、`CustomTags`、`Extensions`、`Versions`、`DocVersion`、`VPreferences`、`Page` 图元与颜色结构
- 增加英文 `README.md`，并新增中文 `README_cn.md`
- 更新发布文本到 `0.1.1`

### 性能

- 优化 XML 反序列化路径，降低 reader 侧重复处理开销

### 说明

- 这次发布继续强化 XML round-trip 和兼容性回归覆盖
- `README.md` 现在是英文版，中文说明保留在 `README_cn.md`

## 0.1.0

首个公开版本。

### 新增

- 基于 OFD XSD 生成的 Rust 强类型 schema
- XML 反序列化与序列化能力
- `parts` 特性下的 OFD 包读取与保存能力
- 生成器 crate `ofdsdk-build`
- 样例驱动的集成测试与 benchmark

### 说明

- 当前版本定位为强类型 OFD SDK
- 兼容策略以生成数据和显式规则为主，不以运行时宽容读取为目标
- `crates.io` 仅发布 `ofdsdk` crate，`ofdsdk-build` 和 `ofdsdk-test` 不对外发布

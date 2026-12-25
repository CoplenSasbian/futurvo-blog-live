---
title: 悠悠有品免费租自动锁单：Android App 抓包、反编译与下单流程
date: 2026-12-26T03:20:00+08:00
summary: 以学习为目的的悠悠有品（youpin898）Android App 逆向结果：PC 扫码与 App 短信登录接口、请求头、加密信封、免费租挂单查询，以及 bff/order/create 的完整下单请求报文和响应字段。不提供密钥、token 或绕过风控的方法。
tags:
  - 逆向工程
  - Android
  - HTTP
  - 学习笔记
  - 自动化
recommend: 90
cover: /images/youyoutool-reverse-engineering/cover.svg
---

这是一次以学习为目的的接口逆向记录，对象是**悠悠有品（youpin898）的 Android App**。文章重点放在逆向结果：登录接口、请求头、免费租挂单查询、加密信封，以及免费租饰品租赁订单的完整请求报文。

文章不会给出真实密钥、token、Cookie 或完整可复用的生产请求；报文里的尖括号都是占位符。涉及平台规则、账号风险和频率限制的部分只作为边界说明。

## 登录接口

悠悠有品有两条登录路径：PC 扫码登录和 App 短信登录。两条路径拿到的 token 都能用于部分接口，但免费租是 App 专有能力，最终下单仍要使用 App 侧 token 和请求头。

### PC 扫码登录

```http
GET https://pc-api.youpin898.com/api/youpin/userAuth/scanCodeLogin/getQRCode?scene=1
Headers:
  deviceId: <32位hex>
  platform: pc
  appType: 1
  AppVersion: 5.26.0
```

返回：

```json
{"code":0,"data":{"qrCodeId":"<二维码ID>","content":"uuyp://url.uuyp.cn/..."}}
```

轮询扫码状态：

```http
GET https://pc-api.youpin898.com/api/youpin/userAuth/scanCodeLogin/getScanStatus?scene=1&qrCodeId=<二维码ID>
```

`status` 为 `0` 表示等待扫码，`1` 表示已扫待确认，`2` 表示已确认并返回 `loginToken`。扫码时勾选“免登录”可以把 token 有效期从约 30 分钟延长到约 10 天。

### App 短信登录

App 的短信登录不是服务器发验证码，而是让用户用手机主动发送一条指定内容的短信，再调用确认接口。

```http
GET https://api.youpin898.com/api/user/Auth/GetSmsUpSignInConfig
```

返回短信目标号码和内容：

```json
{"Code":0,"Data":{"SmsUpNumber":"<短信目标号码>","SmsUpContent":"短信验证"}}
```

手机发送完成后调用：

```http
POST https://api.youpin898.com/api/user/Auth/SmsUpSignIn
Content-Type: application/json

{"Area":86,"Mobile":"<手机号>","DeviceName":"<session>","Sessionid":"<session>"}
```

成功返回 token。实测这条路径拿到过有效期约 42 天的 App token；模拟器没有短信 App，所以模拟器里点“登录并验证”没有反应。

## 请求头

同一个平台有多套网关，PC 网页、H5 和 Android App 的请求头不同。缺关键头会返回版本过低、登录失效或参数错误。

App 侧常见请求头：

```http
content-type: application/json; charset=utf-8
user-agent: okhttp/4.9.3
authorization: <token>
AppType: 4
App-Version: 5.52.2
package-type: uuyp
platform: android
Gameid: 730
deviceType: 1
deviceChannel: official
deviceBrand: <品牌>
currentTheme: Dark
DeviceToken: <32位>
DeviceId: <32位>
deviceId: <32位>
uk: <65位设备标识>
deviceUk: <设备指纹>
Device-Info: {"deviceId":"<32位>","deviceType":"1","hasSteamApp":1,"requestTag":"<tag>","systemName":"Android","systemVersion":"12"}
```

PC 网页侧则是 `platform: pc`、`appType: 1`、`AppVersion: 5.26.0`、`secret-v: h5_v1`、`deviceId`、`uk`、`deviceUk` 和 `authorization`。用 Android 头打 PC 接口会报 `85100 当前app版本过低`。

## 免费租活动与挂单

免费租专区接口不需要登录，可以先用来确认链路：

```http
POST https://api.youpin898.com/api/homepage/v3/zero/rent/queryZeroRentNewMemberPageList
Content-Type: application/json

{"pageIndex":1,"pageSize":20}
```

活动列表返回两个活动编码：`AC100002`（免费领一单）和 `AC100005`（再领一单）。资格和券状态要分开看：活动页接口返回资格信息，活动详情接口更多是券状态。

拿到模板 ID 后，再查具体挂单：

```http
POST https://api.youpin898.com/api/homepage/v3/detail/commodity/list/lease
```

挂单列表返回 `commodityId`、单价、押金、租期等信息。免费租专区没有“剩余库存”接口，列表会轮换，所以程序只能轮询列表并用差集判断新品。

## 加密信封

部分交易接口不接受明文 JSON。请求体先用随机 AES 密钥加密，再把 AES 密钥用 RSA 公钥包裹后放进 `sk` 头；响应则用客户端内置的私钥解开 `sk`，再解出响应体。

```text
请求：
  key32 = 随机 32 位 hex
  body  = hex(AES-256-ECB(JSON, key32))
  sk    = base64(RSA-PKCS1(公钥, key32))

响应：
  sk 头用内置私钥解出 AES 密钥
  再用 AES 解 hex 响应体
```

明文请求返回 `84000 Bad Request`，就是这层信封存在的信号。公钥和私钥都放在客户端里，说明它保护的是传输格式，不是真正的秘密；文章不展示密钥和完整加密实现。

## 自动锁单的四步

真正打通的下单链路是四步：

```text
1. 取挂单  POST /api/homepage/v3/detail/commodity/list/lease
2. 收银台  POST /api/youpin/bff/cashier/lease/v2（信封）
3. 算价    POST /api/youpin/bff/cashier/lease/count/price（信封，可选）
4. 下单    PUT  /api/youpin/bff/order/create（信封）
```

第 2 步返回服务端权威快照，第 4 步必须使用快照里的租期、单价、押金和应付金额，不能使用挂单列表里的旧值。下单成功返回 `code:0`、`orderId` 和 `payString`；`payString` 是支付宝预授权支付串，支付仍由人工完成。

## 完整下单请求报文

`PUT /api/youpin/bff/order/create` 的明文 JSON 结构如下。发送前还要走上面的信封加密，尖括号是占位符：

```json
{
  "commodityId": "<挂单id>",
  "spuId": "<templateId>",
  "commodityListType": 0,
  "leaseDays": "<v2.commodityInfo.commodityLeaseMinDays>",
  "leaseMaxDays": "<v2.commodityInfo.commodityLeaseMaxDays>",
  "unitPrice": "<v2.unitPrice>",
  "depositAmount": "<v2.commodityInfo.commodityLeaseDeposit>",
  "depositModel": 1,
  "subsidyUnitPrice": "",
  "compensationAmount": "",
  "couponNoV2": "",
  "couponDiscountAmountV2": 0,
  "creditPowersCouponNo": "",
  "creditPowersCouponDiscountAmount": 0,
  "creditPowersDiscountPrice": 0,
  "creditPowersDiscountStatus": 0,
  "creditPowersUseFlag": 0,
  "creditPowersPrice": 0,
  "easyLeaseCouponNo": "",
  "easyLeaseCouponDiscountAmount": 0,
  "easyLeaseServiceCharge": 0,
  "chooseEconomicalTask": false,
  "econMemberPopupCheck": false,
  "incrementServiceEnableFlag": 0,
  "incrementServiceVersion": 0,
  "useIncrementServiceFlag": 0,
  "cashBackAmount": "",
  "easyAdText": "",
  "economicalTaskConfig": "",
  "payList": [{"amount": "<v2.payLeaseAmount>", "channelId": "", "payChannel": 1, "payType": 1}],
  "sourceChannel": "app",
  "pageCode": "commodityDetail",
  "requestVersion": "<毫秒时间戳>",
  "activityCode": "",
  "activityId": "",
  "activityList": [],
  "collocationInfo": {},
  "scene": ""
}
```

成功响应：

```json
{"code":0,"data":{"orderId":"<订单号>","payString":"alipay_sdk=...","payType":0,"commodityResultInfo":null}}
```

`commodityResultInfo` 为 `null` 表示锁单成功。锁单成功后支付串交给人工支付，锁单后还有支付超时和释放时间。

## 失败对照

- 带 `commodityList`：锁单返回 `result=2`，提示“商品信息发生变动”。
- 少 `spuId`：同样提示商品信息变动。
- 用挂单列表里的旧押金，而不是收银台快照的 `commodityLeaseDeposit`：同样失败。
- `leaseDays` 用错，例如用 3 而不是最短租期 8：算价直接报参数错误。
- 明文请求交易接口：统一返回 `84000 Bad Request`。

## 学习目的与最后再说这个工具

这次逆向真正练习的是：从真实流量和反编译代码里找证据，区分接口路径、请求方法和业务码，理解客户端加密的边界，以及把零散接口整理成可验证的状态机。文章和代码只用于学习与研究，不提供商业服务，也不提供绕过风控的方法。

这次学习的产物叫 **YouypSniper**，是一个 Avalonia 11 / .NET 10 的 Windows 桌面程序：盯住免费租活动区，按饰品和磨损匹配，命中后自动锁单，再通过 Windows 通知或 Bark 提醒人工支付。它把协议层、任务存储、多账号和界面分开，支持便携版和 MSI 安装包。

GitHub 仓库：[CoplenSasbian/youyp-sniper](https://github.com/CoplenSasbian/youyp-sniper)

Releases 下载：[youyp-sniper Releases](https://github.com/CoplenSasbian/youyp-sniper/releases)

项目以 GPL-3.0 发布，并附加禁止商业用途和衍生作品同样许可的条款；代码按现状提供，不面向生产使用。

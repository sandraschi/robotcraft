# BOM & PRC Sourcing Playbook: Shenzhen/Taobao to Vienna (`AT`)

**Status:** P3 Practical Procurement Guide (2026-10-26).
**Companion Repo:** [`prc-shopping-mcp`](https://github.com/sandraschi/prc-shopping-mcp) (FastMCP server `:11167` + React Webapp `:11168` for Taobao/1688/Xianyu search, Chinese-English robotics lexicon, Superbuy/CSSBuy proxy ordering, and Austria/EU freight calculation).
**Golden Rule:**
1. **Bench 1x `STS3215` + `FE-URT-1` FIRST** (Wave 1, ~EUR 30) to prove the `rust-saschirob-mcp` 1 Mbps serial path before ordering 14+ servos.
2. **Never ship heavy ballast/batteries or safety-chain fuses from China** -- buy LiFePO4 cells, MeanWell PSU, E-stop, fasteners, and sheet stock locally in Vienna/EU.
3. **Split small AliExpress/direct parcels under EUR 150** (IOSS automatic VAT) and route heavy/magnetic Taobao/1688 consolidations via **EU Tax-Free Triangle Air** (`< 5 kg`) or **China-Europe Railway DDP** (`> 5 kg`).

---

## 1. The 5 Procurement Channels for Vienna (`1010-1230 Wien`)

| Channel | When to Use | Payment & Logistics to Vienna | Cost vs. Lead Time |
|---|---|---|---|
| **1. Direct English Shenzhen/EU Stores** *(Seeed Studio, Waveshare, WowRobo, OpenELAB)* | **Wave 1 Bench & Official Kits:** `1x STS3215`, `FE-URT-1` adapter, or complete `SO-ARM101` kits. Check **Seeed EU Warehouse (DE)** first! | Credit Card / PayPal. Direct DHL/DPD to Vienna. | `+15-25%` over CN domestic, zero friction, **4-10 days**. |
| **2. AliExpress ("Choice" / IOSS `< EUR 150`)** | **Wave 1/2 Small Modules:** `OV9281` / `720p` USB cameras, `20A` spring pogo pins, `38 kHz` IR beacon/receiver, `24 MHz` logic analyzer, `XT60` harnesses. | **Austria IOSS Rule:** Keep each checkout **strictly `< EUR 150` intrinsic value**. AliExpress collects 20% Austrian EUSt at checkout via IOSS, bypassing Austrian Post's `EUR 5-10` *Zollstellungsgebuehr* (customs presentation fee) and inspection delays. | Near-domestic price, free Choice air shipping, **7-10 days to Vienna**. |
| **3. Taobao & 1688 via Proxy Forwarder** *(Superbuy / CSSBuy / Basetao)* | **Wave 2 & 3 Core Actuators & Lift Column:** Bulk `STS3215` (`CNY 95` / ~EUR 12.50), `STS3095` (`95 kg-cm` shoulder servo), `Damiao DM-J4340` (`CNY 780`), `RobStride 02`, and **3-Stage Telescopic Column** (`三节电动升降柱`). | Paste Taobao/1688 URLs into [`prc-shopping-mcp`](https://github.com/sandraschi/prc-shopping-mcp) or Superbuy/CSSBuy. Agent buys domestically, inspects at **Guangdong warehouse** with **3-6 HD QC photos** (verify `12V` vs `7.4V` sticker and `25T` spline!), removes bulky retail boxes, and consolidates. | **40-60% cheaper** than EU resellers; unlocks domestic-only SKUs (`STS3095`, 1688 columns). |
| **4. Direct Taobao/1688 + Alipay -> Forwarder Suite** *(Advanced / Lowest Fee)* | Custom 1688 factory orders (e.g., custom `700 mm` stroke 3-stage lift column with `280 x 280 mm` mounting pattern). | Link European Visa/Mastercard (Revolut/Wise) to the **Alipay App** (**0% Alipay fee on transactions `< CNY 200`**, 3% above `CNY 200`). Use [`prc-shopping-mcp`](https://github.com/sandraschi/prc-shopping-mcp) Playwright session or mobile app to ship (`CNY 0-12` SF Express) to your personal Guangdong forwarder suite address, then consolidate to Vienna. | **0% proxy fee**, raw interbank CNY rate. |
| **5. Xianyu (`闲鱼` Surplus) via Proxy** | **High-Value Sensors & Salvage:** Teardown/surplus **Slamtec RPLiDAR A1M8 / C1 / A2** (`CNY 110-220` / **~EUR 14-29** vs EUR 200+ new!), DJI Ronin BLDC gimbal motors, Unitree Go1/Go2 joints. | Order via Superbuy/CSSBuy Xianyu agent with note: *"Require seller UART/spin test video before dispatch; buy only from `芝麻信用极好` (Excellent Sesame Credit) sellers."* | **70-85% savings** on LiDAR & BLDC hardware. |
| **6. Vienna / EU Local** *(Conrad, Reichelt, Schraubenking, NKON)* | **Heavy, Safety-Critical, or Fastener Items:** `24 kg` LiFePO4 battery/ballast (`12.8V 50Ah-100Ah` - local ballast variant; design pack is the 25.6V 20Ah unit), MeanWell `12V` PSU, `30A` fuses, mushroom E-stop, `80 mm` heavy-duty casters, metric bolts. | **Conrad Wien** (*Meiselmarkt / SCS*), **Reichelt.at**, **Schraubenking.at** (Vienna/AT metric stainless fasteners), **NKON.nl** (EU LiFePO4 cells/packs via DPD to Vienna in 3 days). | CE-certified safety chain, no heavy air-freight penalty, **same-day to 3 days**. |

---

## 2. Shipping Lines from Guangdong Warehouse to Vienna (`AT`)

Robotics parts trigger two specific Chinese export filters that normal clothing/consumer parcels do not:
- **Permanent Magnets (`弱磁` / Weak Magnetic Cargo):** Every servo (`STS3215`/`STS3095`), BLDC joint (`DM-J4340`), and geared DC drive motor contains neodymium/ferrite magnets. Standard China Post Air Mail often rejects them at airport X-ray.
- **High Density / Weight (`> 5 kg`):** The 3-stage steel telescopic desk column (`8-11 kg`) and `200 mm` geared wheel motors (`2.5 kg/pair`) are expensive on volumetric air lines.

### Recommended Forwarding Lines to Austria:
1. **For Servos, Cameras, Controllers, LiDAR (`0.5 - 4.5 kg`):**
   - **Line:** **EU Tax-Free Air Preferential Line / DHL Tariffless Triangle Line** (Superbuy / CSSBuy).
   - **How it works:** Accepts weak-magnetic motors (`内置电/弱磁`), flies bulk-cleared into **Amsterdam (`AMS`)** or **Liege (`LGG`)**, and hands over to **DPD Austria / Post AT / DHL Paket** for final delivery in Vienna.
   - **Cost & Time:** `~USD 18 base + USD 8-10/kg`, **8-12 calendar days**, **all customs duty & 20% EUSt included (DDP)**.
2. **For the 3-Stage Steel Lift Column, Extrusions & Heavy Motors (`5 - 20 kg`):**
   - **Line:** **China-Europe Railway Express DDP (`中欧班列` / Railway Duty-Free Line)** or **UPS/DPD Heavy Sea-Rail DDP**.
   - **How it works:** Overland rail container from Yiwu/Chongqing/Shenzhen -> Duisburg/Budapest -> DPD Austria truck to Vienna. Explicitly permits heavy steel actuators and magnetic motors.
   - **Cost & Time:** `~USD 15 base + USD 3.80-5.00/kg` (**~EUR 45-65 total for a 10 kg lift + motor box** vs EUR 160+ by air!), **22-30 calendar days**, **100% tax-free DDP**.

---

## 3. Exact Chinese Search Queries (Taobao / 1688 / Xianyu Cheat Sheet)

Copy-paste these directly into [`prc-shopping-mcp`](https://github.com/sandraschi/prc-shopping-mcp) (`http://127.0.0.1:11168`) or Taobao/1688:

| Component | Exact Chinese Search Query | Target Store / Brand | Typical CN Price |
|---|---|---|---|
| **Feetech `STS3215` (12V 30kg-cm)** | `飞特舵机 STS3215 12V 30kg 磁编码总线舵机` | `FEETECH飞特模型旗舰店` (Taobao) / `深圳市飞特模组` (1688) | `CNY 92-105` (~EUR 12-14) |
| **Feetech `STS3250` (12V 50kg-cm)** | `飞特舵机 STS3250 12V 50kg 金属外壳总线舵机` | `FEETECH飞特模型旗舰店` | `CNY 245-280` (~EUR 32-36) |
| **Feetech `STS3095` (12V 95kg-cm)** | `飞特舵机 STS3095 12V 大扭矩串行总线舵机` / `SM85CL` | `深圳市飞特模组` (1688 factory inquiry) | `CNY 450-580` (~EUR 58-75) |
| **Feetech USB/TTL/RS485 Adapter** | `飞特 FE-URT-1 串口总线舵机调试板 USB转TTL RS485` | `FEETECH飞特模型旗舰店` | `CNY 35-45` (~EUR 4.50-6) |
| **SO-ARM101 / LeRobot Arm Kit** | `SO-ARM100 机械臂套件 LeRobot 开源机械臂` | Taobao Maker Stores / Seeed Studio CN | `CNY 680-850` / arm (~EUR 88-110) |
| **3-Stage Telescopic Lift Column** | `三节电动升降柱 12V 24V 行程700mm 直流推杆立柱` | `捷昌线性驱动` (Jiecang) / `乐歌` (Loctek) / Dongguan 1688 | `CNY 420-680` (~EUR 55-88) |
| **200mm Drive Wheels + 24V Motors** | `200mm 橡胶主动轮 24V行星减速电机 带编码器 机器人底盘轮` | Taobao AGV/AMR Chassis Shops | `CNY 130-190` / side (~EUR 17-25; 12V price, re-check for 24V) |
| **Slamtec RPLiDAR A1M8 / C1** | `思岚激光雷达 RPLIDAR A1M8` or `思岚 C1 激光雷达` | **Xianyu (`闲鱼`)** pull or `Slamtec旗舰店` (Taobao) | `CNY 120-200` (Xianyu) / `CNY 550` (New C1) |
| **Global Shutter Wrist Cam (`OV9281`)** | `OV9281 全局快门摄像头模组 USB 免驱 120帧 广角` | `玖洲光学` / Shenzhen Camera Module 1688 | `CNY 75-110` (~EUR 10-14) |
| **Damiao `DM-J4340-2EC` (Exceed QDD)** | `达妙电机 DM-J4340-2EC 关节电机 27Nm 双编码器 MIT模式` | `达妙科技企业店` (Taobao) | `CNY 780-890` (~EUR 101-115) |
| **RobStride `02` (Exceed QDD)** | `灵足时代 RobStride 02 关节电机 17Nm 一体化准直驱` | `灵足时代旗舰店` (Taobao) / OpenELAB | `CNY 1,299-1,499` (~EUR 168-195) |
| **20A Dock Spring Pogo Contacts** | `大电流弹簧顶针连接器 20A 磁吸充电电极 机器人回充触点` | Shenzhen Connector 1688 / AliExpress | `CNY 25-45` (~EUR 3.50-6) |

---

## 4. Updated `saschibot` BOM (Anti-Tip `680 x 540 mm` Base + Landscape Head)

| Subsystem | Part & Spec | Qty | Best Channel | Est. Unit Cost (EUR) | Notes |
|---|---|---|---|---|---|
| **Bench (Wave 1)** | Feetech `STS3215` (12V, 30 kg-cm) + `FE-URT-1` USB bus board | 1 + 1 | AliExpress Choice / WowRobo | `EUR 28` set | **Order Day 1.** Proves `rust-saschirob-mcp` live serial + `SYNC_WRITE`/`SYNC_READ`. |
| **Arms (Match)** | `STS3095` (95 kg-cm / 9.3 N-m) shoulder pitch/roll + elbow | 4 | 1688 / Taobao via Proxy | `EUR 65` ea (`EUR 260`) | Required for `1.5 kg` payload at `0.55 m` reach (`8.1 N-m` static). |
| **Arms & Grippers** | `STS3215` (12V, 30 kg-cm) wrists (6) + grippers (2) + head pan/tilt (2) + 2 spares | 12 | Taobao `FEETECH旗舰店` via Proxy | `EUR 13` ea (`EUR 156`) | Single bulk box via EU Tax-Free Triangle Air. |
| **Gripper HW** | `MF106ZZ` flanged bearings (`6x10x3 mm`) + M2/M3 dowel pins + springs | 1 pack | AliExpress Choice (`< EUR 150`) | `EUR 12` | Print Robonine `84 mm` parallel jaw shells at TMW techLAB (`~170 g` PLA+/PETG). |
| **Lift Column** | 3-Stage Telescopic Column (`700 mm` stroke, `0.5x` middle stage mimic, 12V/24V + Hall encoder) | 1 | 1688 / Taobao via **Railway DDP** | `EUR 75` (+ `EUR 45` rail) | Bolt to `280 x 280 x 40 mm` flanged pedestal on the `680 x 540 mm` deck. |
| **Drive Base** | `200 mm x 55 mm` rubber drive wheels + `24V` planetary gearmotors w/ encoders (run direct off the 24V bus, per `ELECTRICAL_POWER_SCHEMATIC.md`; decided 2026-12-19) (`y = +-305 mm`, `665 mm` outer stance; moved from 298 on 2026-12-19 for deck-edge clearance) | 2 | Taobao via Proxy | `EUR 24` ea (`EUR 48`) | Wide `665 mm` stance exceeds `510 mm` shoulder span while clearing `750-800 mm` Vienna doors. |
| **Rear Casters & Horns (Option B)** | `2x 80 mm` heavy-duty polyurethane rear swivel casters + `2x` 3D-printed front anti-tip ski horns | 2 + 2 | Casters: Hornbach/Schraubenking; Horns: techLAB | `EUR 14` | Option B front-drive: casters at $x = -245\,\text{mm}, y = \pm 220\,\text{mm}$; horns at $x = +355\,\text{mm}$ ($15\,\text{mm}$ ground clearance). (Option A show config uses 4 corner casters.) |
| **Base Deck & Ballast** | `680 x 540 mm` Multiplex/Alu deck + **`12.8V 50Ah-100Ah LiFePO4` battery + steel ballast (`24 kg` total low-CoG)** | 1 set | **Vienna/EU Local** (Happylab + NKON.nl) | `EUR 180` | Rear ballast bay ($x = -130\,\text{mm}$) acts as counterweight against forward arm reach. |
| **Head Sensors** | Slamtec `RPLiDAR C1` (new) or `A1M8` (Xianyu pull) | 1 | Xianyu / Taobao via Proxy | `EUR 25-68` | Top turret (`z = +110 mm` above head shell). |
| **Cameras & Wrist Eye** | `2x OV9734/OV9281` macro wrist cams w/ LED ring + `2x 720p/1080p` head brow cams | 4 | AliExpress Choice / Taobao | `EUR 48` total | Wrist micro-cam peers directly into kettles, coffee canisters, and medicine labels. |
| **Domestic Add-Ons** | Modular IKEA VARIERA / Eurobox cargo tray, 12V mini cordless vacuum pod, spray adapter | 1 set | IKEA Wien / Hornbach / TMW techLAB | `EUR 35` | Offloads holding torque; robot cleans countertops with lightweight $<120\,\text{g}$ wand. |
| **Head Visor & Audio** | `3.5-5 in` status LED/TFT (cyan eyes + status bar) + USB full-duplex mic array + speaker | 1 set | AliExpress Choice | `EUR 42` | Fits inside the `130 x 210 x 150 mm` landscape white head shell. |
| **Compute** | Raspberry Pi 5 (`8 GB`) + NVMe HAT + dual-channel CAN/RS485 HAT | 1 | **Vienna/EU Local** (Reichelt.at / RPishop.cz) | `EUR 95` | Onboard 50 Hz `SYNC_WRITE`/`SYNC_READ` control loop; VLA/Active Inference on RTX 4090 (`Goliath`). |
| **Power & Safety** | MeanWell `LRS-350-12` bench PSU with its `30A` MIDI fuse (12 V bench/LV config only; the robot runs the DT 25.6 V pack with a `40A` ANL main fuse per `ELECTRICAL_POWER_SCHEMATIC.md`, decided 2026-12-19), mushroom E-stop, `BTS7960` lift/wheel H-bridges | 1 set | **Vienna Local** (Conrad Wien / Reichelt.at) | `EUR 65` | **Never cheap out on the safety chain.** |
| **Dock Station** | `20A` spring pogo contacts + `38 kHz` IR beacon/TSOP + `600 x 600 mm` pad wood + AprilTag `36h11` id 7 | 1 set | Contacts: AliExpress; Wood: techLAB/Obi Wien | `EUR 25` | AprilTag printed on matte heavy paper (`160 x 160 mm`). |

---

## 5. Execution Wave Schedule

1. **Wave 1 (This Week -- ~EUR 40, Zero Risk):**
   - Order **`1x Feetech STS3215 (12V)` + `1x FE-URT-1` USB adapter** (AliExpress Choice or WowRobo) + **`MF106ZZ` bearings**.
   - Book **TMW techLAB** orientation slot and print 1x Robonine parallel-jaw gripper (`~170 g`) to test live `rust-saschirob-mcp` serial commands (`servo.ping`, `servo.read`, `servo.write`, `servo.protect`).
2. **Wave 2 (Once Wave 1 Bench Passes -- Long-Lead PRC Rail & Air):**
   - Place **1688 / Taobao Proxy Order** via [`prc-shopping-mcp`](https://github.com/sandraschi/prc-shopping-mcp) (Superbuy/CSSBuy):
     - **Parcel A (China-Europe Railway DDP, ~25 days):** 3-stage `700 mm` telescopic column + `2x 200 mm` geared drive wheels + aluminum extrusion brackets.
     - **Parcel B (EU Tax-Free Triangle Air, ~10 days):** `12x STS3215` + `4x STS3095` (or `2x Damiao DM-J4340` for Exceed shoulders) + `RPLiDAR C1/A1` + `4x USB cameras`.
3. **Wave 3 (While Parcel A & B Are in Transit -- Vienna Local Build):**
   - **Happylab Wien (1020):** Cut the **`680 x 540 mm` anti-tip base deck** on the Trotec Speedy 400 / CNC router, machine the **`280 x 280 mm` column pedestal**, and print the **`130 x 210 x 150 mm` landscape head shell**.
   - **TMW techLAB (1140):** Batch-print both SO-101 arm shell sets and laser-cut the dark acrylic visor bezel.
   - **Vienna Local:** Pick up `4x 80 mm` corner casters (Hornbach/Schraubenking - Option A show config; Option B needs 2x + printed horns), `12.8V LiFePO4` battery (NKON.nl - local ballast variant), and fuse/E-stop/PSU hardware (Conrad Wien / Reichelt).

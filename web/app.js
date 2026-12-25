// M75 Studio — Unified Frontend (Linux Desktop AppImage + Mobile PWA + Android Native APK)
'use strict';

// ==================== 1. DỮ LIỆU PHẦN CỨNG XINMENG M75 ====================
const M75_KEYS = [
  { code:0x29, name:'Esc',     idx:1,   row:0, col:0,  x:84,  y:28,  w:27, h:27 },
  { code:0x3A, name:'F1',      idx:2,   row:0, col:2,  x:135, y:28,  w:27, h:27 },
  { code:0x3B, name:'F2',      idx:3,   row:0, col:3,  x:175, y:28,  w:27, h:27 },
  { code:0x3C, name:'F3',      idx:4,   row:0, col:4,  x:215, y:28,  w:27, h:27 },
  { code:0x3D, name:'F4',      idx:5,   row:0, col:5,  x:255, y:28,  w:27, h:27 },
  { code:0x3E, name:'F5',      idx:6,   row:0, col:6,  x:305, y:28,  w:27, h:27 },
  { code:0x3F, name:'F6',      idx:7,   row:0, col:7,  x:345, y:28,  w:27, h:27 },
  { code:0x40, name:'F7',      idx:8,   row:0, col:8,  x:385, y:28,  w:27, h:27 },
  { code:0x41, name:'F8',      idx:9,   row:0, col:9,  x:425, y:28,  w:27, h:27 },
  { code:0x42, name:'F9',      idx:10,  row:0, col:10, x:476, y:28,  w:27, h:27 },
  { code:0x43, name:'F10',     idx:11,  row:0, col:11, x:516, y:28,  w:27, h:27 },
  { code:0x44, name:'F11',     idx:12,  row:0, col:12, x:556, y:28,  w:27, h:27 },
  { code:0x45, name:'F12',     idx:13,  row:0, col:13, x:596, y:28,  w:27, h:27 },
  { code:0x4C, name:'Del',     idx:119, row:0, col:14, x:647, y:28,  w:27, h:27 },
  { code:0x35, name:'~`',      idx:19,  row:1, col:0,  x:84,  y:80,  w:27, h:27 },
  { code:0x1E, name:'1',       idx:20,  row:1, col:1,  x:125, y:80,  w:27, h:27 },
  { code:0x1F, name:'2',       idx:21,  row:1, col:2,  x:165, y:80,  w:27, h:27 },
  { code:0x20, name:'3',       idx:22,  row:1, col:3,  x:205, y:80,  w:27, h:27 },
  { code:0x21, name:'4',       idx:23,  row:1, col:4,  x:245, y:80,  w:27, h:27 },
  { code:0x22, name:'5',       idx:24,  row:1, col:5,  x:285, y:80,  w:27, h:27 },
  { code:0x23, name:'6',       idx:25,  row:1, col:6,  x:325, y:80,  w:27, h:27 },
  { code:0x24, name:'7',       idx:26,  row:1, col:7,  x:365, y:80,  w:27, h:27 },
  { code:0x25, name:'8',       idx:27,  row:1, col:8,  x:405, y:80,  w:27, h:27 },
  { code:0x26, name:'9',       idx:28,  row:1, col:9,  x:445, y:80,  w:27, h:27 },
  { code:0x27, name:'0',       idx:29,  row:1, col:10, x:486, y:80,  w:27, h:27 },
  { code:0x2D, name:'-_',      idx:30,  row:1, col:11, x:526, y:80,  w:27, h:27 },
  { code:0x2E, name:'=+',      idx:31,  row:1, col:12, x:566, y:80,  w:27, h:27 },
  { code:0x2A, name:'Bksp',    idx:103, row:1, col:13, x:607, y:80,  w:67, h:27 },
  { code:0x4A, name:'Home',    idx:117, row:1, col:14, x:687, y:80,  w:27, h:27 },
  { code:0x2B, name:'Tab',     idx:37,  row:2, col:0,  x:84,  y:120, w:48, h:27 },
  { code:0x14, name:'Q',       idx:38,  row:2, col:1,  x:145, y:120, w:27, h:27 },
  { code:0x1A, name:'W',       idx:39,  row:2, col:2,  x:185, y:120, w:27, h:27 },
  { code:0x08, name:'E',       idx:40,  row:2, col:3,  x:225, y:120, w:27, h:27 },
  { code:0x15, name:'R',       idx:41,  row:2, col:4,  x:265, y:120, w:27, h:27 },
  { code:0x17, name:'T',       idx:42,  row:2, col:5,  x:305, y:120, w:27, h:27 },
  { code:0x1C, name:'Y',       idx:43,  row:2, col:6,  x:345, y:120, w:27, h:27 },
  { code:0x18, name:'U',       idx:44,  row:2, col:7,  x:385, y:120, w:27, h:27 },
  { code:0x0C, name:'I',       idx:45,  row:2, col:8,  x:425, y:120, w:27, h:27 },
  { code:0x12, name:'O',       idx:46,  row:2, col:9,  x:466, y:120, w:27, h:27 },
  { code:0x13, name:'P',       idx:47,  row:2, col:10, x:506, y:120, w:27, h:27 },
  { code:0x2F, name:'[{',      idx:48,  row:2, col:11, x:546, y:120, w:27, h:27 },
  { code:0x30, name:']}',      idx:49,  row:2, col:12, x:586, y:120, w:27, h:27 },
  { code:0x31, name:'\\|',     idx:67,  row:2, col:13, x:626, y:120, w:47, h:27 },
  { code:0x4D, name:'End',     idx:120, row:2, col:14, x:687, y:120, w:27, h:27 },
  { code:0x39, name:'Caps',    idx:55,  row:3, col:0,  x:84,  y:160, w:58, h:27 },
  { code:0x04, name:'A',       idx:56,  row:3, col:1,  x:155, y:160, w:27, h:27 },
  { code:0x16, name:'S',       idx:57,  row:3, col:2,  x:195, y:160, w:27, h:27 },
  { code:0x07, name:'D',       idx:58,  row:3, col:3,  x:235, y:160, w:27, h:27 },
  { code:0x09, name:'F',       idx:59,  row:3, col:4,  x:275, y:160, w:27, h:27 },
  { code:0x0A, name:'G',       idx:60,  row:3, col:5,  x:315, y:160, w:27, h:27 },
  { code:0x0B, name:'H',       idx:61,  row:3, col:6,  x:355, y:160, w:27, h:27 },
  { code:0x0D, name:'J',       idx:62,  row:3, col:7,  x:395, y:160, w:27, h:27 },
  { code:0x0E, name:'K',       idx:63,  row:3, col:8,  x:435, y:160, w:27, h:27 },
  { code:0x0F, name:'L',       idx:64,  row:3, col:9,  x:476, y:160, w:27, h:27 },
  { code:0x33, name:';:',      idx:65,  row:3, col:10, x:516, y:160, w:27, h:27 },
  { code:0x34, name:'\'"',     idx:66,  row:3, col:11, x:556, y:160, w:27, h:27 },
  { code:0x28, name:'Enter',   idx:85,  row:3, col:13, x:597, y:160, w:76, h:27 },
  { code:0x4B, name:'PgUp',    idx:118, row:3, col:14, x:687, y:160, w:27, h:27 },
  { code:0xE1, name:'Shift_L', idx:73,  row:4, col:0,  x:84,  y:200, w:78, h:27 },
  { code:0x1D, name:'Z',       idx:74,  row:4, col:2,  x:175, y:200, w:27, h:27 },
  { code:0x1B, name:'X',       idx:75,  row:4, col:3,  x:215, y:200, w:27, h:27 },
  { code:0x06, name:'C',       idx:76,  row:4, col:4,  x:255, y:200, w:27, h:27 },
  { code:0x19, name:'V',       idx:77,  row:4, col:5,  x:295, y:200, w:27, h:27 },
  { code:0x05, name:'B',       idx:78,  row:4, col:6,  x:335, y:200, w:27, h:27 },
  { code:0x11, name:'N',       idx:79,  row:4, col:7,  x:375, y:200, w:27, h:27 },
  { code:0x10, name:'M',       idx:80,  row:4, col:8,  x:416, y:200, w:27, h:27 },
  { code:0x36, name:',<',      idx:81,  row:4, col:9,  x:456, y:200, w:27, h:27 },
  { code:0x37, name:'.>',      idx:82,  row:4, col:10, x:496, y:200, w:27, h:27 },
  { code:0x38, name:'/?',      idx:83,  row:4, col:11, x:536, y:200, w:27, h:27 },
  { code:0xE5, name:'Shift_R', idx:84,  row:4, col:12, x:576, y:200, w:58, h:27 },
  { code:0x52, name:'↑',       idx:101, row:4, col:13, x:646, y:200, w:27, h:27 },
  { code:0x4E, name:'PgDn',    idx:121, row:4, col:14, x:687, y:200, w:27, h:27 },
  { code:0xE0, name:'Ctrl',    idx:91,  row:5, col:0,  x:84,  y:241, w:38, h:27 },
  { code:0xE3, name:'Win',     idx:92,  row:5, col:1,  x:135, y:241, w:38, h:27 },
  { code:0xE2, name:'Alt',     idx:93,  row:5, col:2,  x:185, y:241, w:38, h:27 },
  { code:0x2C, name:'Space',   idx:94,  row:5, col:6,  x:236, y:241, w:237,h:27 },
  { code:0xAF, name:'Fn',      idx:96,  row:5, col:10, x:486, y:241, w:38, h:27 },
  { code:0xE4, name:'Ctrl_R',  idx:98,  row:5, col:11, x:536, y:241, w:38, h:27 },
  { code:0x50, name:'←',       idx:99,  row:5, col:12, x:607, y:241, w:27, h:27 },
  { code:0x51, name:'↓',       idx:100, row:5, col:13, x:646, y:241, w:27, h:27 },
  { code:0x4F, name:'→',       idx:102, row:5, col:14, x:687, y:241, w:27, h:27 },
];

const LIGHT_MODES = [
  { id: 1,  name: 'Đèn tĩnh',    en: 'Static' },
  { id: 2,  name: 'Bật đơn phím',en: 'SingleOn' },
  { id: 3,  name: 'Tắt đơn phím',en: 'SingleOff' },
  { id: 4,  name: 'Lấp lánh',    en: 'Glittering' },
  { id: 5,  name: 'Mưa rơi',     en: 'Falling' },
  { id: 6,  name: 'Đa sắc',      en: 'Colourful' },
  { id: 7,  name: 'Nhịp thở',    en: 'Breath' },
  { id: 8,  name: 'Phổ màu',     en: 'Spectrum' },
  { id: 9,  name: 'Lan tỏa',     en: 'Outward' },
  { id: 10, name: 'Cuộn sóng',   en: 'Scrolling' },
  { id: 11, name: 'Sóng cầu vồng',en: 'Rolling' },
  { id: 12, name: 'Xoay vòng',   en: 'Rotating' },
  { id: 13, name: 'Bùng nổ',     en: 'Explode' },
  { id: 14, name: 'Phóng tia',   en: 'Launch' },
  { id: 15, name: 'Gợn sóng',    en: 'Ripples' },
  { id: 16, name: 'Dòng chảy',   en: 'Flowing' },
  { id: 17, name: 'Nhịp đập',    en: 'Pulsating' },
  { id: 18, name: 'Nghiêng sáng',en: 'Tilt' },
  { id: 19, name: 'Sao băng',    en: 'Shuttle' },
  { id: 0,  name: 'Tắt LED',     en: 'LED Off' },
];

const QUICK_SWATCHES = ['#7C3AED','#F43F5E','#06B6D4','#10B981','#F59E0B','#3B82F6','#EC4899','#FFFFFF','#FF4500','#A3E635'];

const SIDE_LIGHT_MODES = [
  { id: 0x20, name: 'Chảy dọc RGB', swatch: 'linear-gradient(135deg,#7C3AED,#06B6D4,#F43F5E)', color: null },
  { id: 0x28, name: 'Chuyển sắc Neon', swatch: 'linear-gradient(135deg,#EC4899,#FACC15,#22D3EE)', color: null },
  { id: 0x21, name: 'Đỏ rực', swatch: '#FF1744', color: '#FF1744' },
  { id: 0x22, name: 'Vàng Gold', swatch: '#FFD600', color: '#FFD600' },
  { id: 0x23, name: 'Xanh lá', swatch: '#00E676', color: '#00E676' },
  { id: 0x24, name: 'Xanh băng', swatch: '#00E5FF', color: '#00E5FF' },
  { id: 0x25, name: 'Xanh dương', swatch: '#2979FF', color: '#2979FF' },
  { id: 0x26, name: 'Hồng tím', swatch: '#FF2EDB', color: '#FF2EDB' },
  { id: 0x27, name: 'Trắng sáng', swatch: '#FFFFFF', color: '#FFFFFF' },
  { id: 0x29, name: 'Tắt LED 2 bên', swatch: '#1E293B', color: 'off' },
];

const LIVE_FX_LIST = [
  { id: 'heartbeat',          name: 'Nhịp tim Tím → Trái Tim Đỏ', sub: 'Tia tím ECG chạy vào Trái Tim Đỏ 21 phím bừng sáng đập 2 nhịp', grad: 'linear-gradient(90deg,#C026D3,#E600FF 45%,#FF0018 55%,#FF4D6D)', badge: 'HOT' },
  { id: 'wave_heartbeat_fast',name: 'Xung Nhịp Tim 30 FPS',        sub: 'Tia tím chạy -> bùng đỏ 30 FPS siêu mượt trên 2.4GHz (0 lag)',   grad: 'linear-gradient(90deg,#A855F7,#E600FF,#FF1744)', badge: '30FPS' },
  { id: 'wave_rainbow',       name: 'Sóng Cầu Vồng 30 FPS',        sub: 'Sóng cầu vồng cuộn 21 cột 30 FPS trên 2.4GHz (0 ghi Flash)',     grad: 'linear-gradient(90deg,#FF0055,#FFCC00,#00FF99,#00CCFF)', badge: '30FPS' },
  { id: 'wave_cyber',         name: 'Sóng Cyber Tím 30 FPS',       sub: 'Sóng đôi Tím-Cyan cực mượt 30 FPS trên 2.4GHz không dây',        grad: 'linear-gradient(90deg,#7C3AED,#E600FF,#06B6D4)', badge: '30FPS' },
  { id: 'wave_laser',         name: 'Laser Quét Ngang 30 FPS',     sub: 'Tia laser đỏ quét qua lại trên nền tím 30 FPS cực êm',           grad: 'linear-gradient(90deg,#3B0764,#FF0033,#3B0764)', badge: '30FPS' },
  { id: 'wave_ocean',         name: 'Sóng Đại Dương 30 FPS',       sub: 'Sóng tròn xanh băng lan tỏa từ tâm ở 30 FPS trên 2.4GHz',        grad: 'linear-gradient(90deg,#1D4ED8,#06B6D4,#BAE6FD)', badge: '30FPS' },
  { id: 'aurora',             name: 'Bắc Cực Quang',               sub: 'Dải sáng ngọc lục bảo & tím bồng bềnh Per-Key 24-bit',           grad: 'linear-gradient(90deg,#10B981,#06B6D4,#A855F7)' },
  { id: 'matrix',             name: 'Mưa Ma Trận',                 sub: 'Giọt xanh mã nguồn rơi từng cột với đầu trắng chói',             grad: 'linear-gradient(90deg,#052E16,#22C55E,#BBF7D0)' },
  { id: 'fire',               name: 'Lửa Trại Rực Cháy',           sub: 'Ngọn lửa đỏ-cam-vàng bập bùng từ hàng dưới bốc lên',             grad: 'linear-gradient(90deg,#DC2626,#F97316,#FDE047)' },
  { id: 'fireworks',          name: 'Pháo Hoa Đêm',                sub: 'Bắn sáng và nổ tung vòng tròn rực rỡ trên 81 phím',              grad: 'linear-gradient(90deg,#F43F5E,#FACC15,#38BDF8)' },
  { id: 'meteor',             name: 'Mưa Sao Băng',                sub: 'Các vệt sao băng sáng chói có đuôi dài xé ngang phím',           grad: 'linear-gradient(90deg,#3B0764,#E600FF,#FFFFFF)' },
  { id: 'cyber_scan',         name: 'Sóng Quét Cyberpunk',         sub: 'Hai tia laser màu chính/phụ quét giao nhau qua lại',             grad: 'linear-gradient(90deg,#E600FF,#06B6D4,#FF0055)' },
  { id: 'galaxy',             name: 'Vòng Xoáy Thiên Hà',          sub: 'Xoắn ốc vũ trụ đa sắc xoay quanh tâm bàn phím',                  grad: 'linear-gradient(90deg,#6366F1,#EC4899,#06B6D4)' },
  { id: 'ocean',              name: 'Giọt Nước Đại Dương',         sub: 'Vòng sóng tròn xanh băng lan tỏa đồng tâm mượt mà',              grad: 'linear-gradient(90deg,#0284C7,#22D3EE,#BAE6FD)' },
  { id: 'sakura',             name: 'Hoa Anh Đào Rơi',             sub: 'Cánh hoa hồng phấn rơi chéo trên nền tím đêm dịu mắt',           grad: 'linear-gradient(90deg,#701A75,#F472B6,#FCE7F3)' },
  { id: 'police',             name: 'Siêu Xe Hyper Strobe',        sub: 'Nháy nhịp xanh dương - trắng - đỏ thể thao 2 nửa phím',          grad: 'linear-gradient(90deg,#2563EB,#FFFFFF,#EF4444)' },
  { id: 'prism_wave',         name: 'Cầu Vồng Lăng Kính 3D',       sub: 'Dải quang phổ 24-bit cuộn chéo độ chói tối đa',                  grad: 'linear-gradient(90deg,#FF0055,#FFCC00,#00FF99,#00CCFF,#AA00FF)' },
];

const ECG_KEYS_SET = new Set([55, 56, 74, 92, 75, 57, 41, 24, 42, 59, 60]);
const HEART_KEYS_SET = new Set([26, 27, 29, 30, 43, 44, 45, 46, 47, 48, 61, 62, 63, 64, 65, 66, 79, 80, 81, 82, 96]);

const PRO_PRESETS = [
  { id:'ecg_heart', name:'Nhịp tim Tím-Đỏ', sub:'Đường ECG tím + Trái tim đỏ', grad:'linear-gradient(90deg,#E600FF,#FF0018)', fn:(k) => HEART_KEYS_SET.has(k.idx) ? [255,0,20] : ECG_KEYS_SET.has(k.idx) ? [230,0,255] : [0,0,0] },
  { id:'cyberpunk', name:'Cyberpunk 2077', sub:'Tím Neon + Cyan + Hồng', grad:'linear-gradient(90deg,#7C3AED,#06B6D4,#F43F5E)', fn:(k) => k.col < 5 ? [180,60,255] : k.col < 10 ? [0,235,255] : [255,40,100] },
  { id:'fps_pro',   name:'FPS Pro WASD',   sub:'Nổi bật WASD, Ctrl, Space', grad:'linear-gradient(90deg,#EF4444,#F59E0B,#1E293B)', fn:(k) => ['W','A','S','D'].includes(k.name) ? [255,20,50] : ['Shift_L','Ctrl','Space','R','E','Q','1','2','3'].includes(k.name) ? [255,220,0] : [30,45,110] },
  { id:'moba',      name:'MOBA QWER',      sub:'Tối ưu QWER + D/F + 1-6', grad:'linear-gradient(90deg,#06B6D4,#8B5CF6,#10B981)', fn:(k) => ['Q','W','E','R'].includes(k.name) ? [0,240,255] : ['D','F','B','Space'].includes(k.name) ? [255,40,95] : ['1','2','3','4','5','6'].includes(k.name) ? [0,255,140] : [45,35,95] },
  { id:'synthwave', name:'Synthwave 84',   sub:'Hoàng hôn Magenta → Cam', grad:'linear-gradient(90deg,#EC4899,#F97316,#FACC15)', fn:(k) => lerpRGB([255,40,170],[255,215,0], k.row/5) },
  { id:'sakura',    name:'Sakura Blossom', sub:'Hồng đào & Trắng tinh khôi', grad:'linear-gradient(90deg,#F472B6,#FBCFE8,#FFFFFF)', fn:(k) => (k.row === 0 || k.col === 0 || k.col >= 13) ? [255,95,180] : [255,225,240] },
  { id:'matrix',    name:'Matrix Rain',    sub:'Xanh mã nguồn cổ điển', grad:'linear-gradient(90deg,#052E16,#10B981,#4ADE80)', fn:(k) => [10, 140 + ((k.col * 37 + k.row * 53) % 115), 55] },
  { id:'dev_ide',   name:'Dev IDE Focus',  sub:'Vim HJKL + Arrows + F-Row', grad:'linear-gradient(90deg,#0284C7,#06B6D4,#A78BFA)', fn:(k) => ['H','J','K','L','↑','↓','←','→'].includes(k.name) ? [0,255,155] : k.row === 0 ? [180,120,255] : ['Esc','Enter','Tab','Bksp'].includes(k.name) ? [255,45,95] : [0,180,220] },
  { id:'nordic',    name:'Nordic Ice',     sub:'Băng giá Bắc Âu dịu mắt', grad:'linear-gradient(90deg,#1E3A8A,#38BDF8,#E0F2FE)', fn:(k) => lerpRGB([40,200,255],[235,248,255], k.col/14) },
];

// Ánh xạ event.code trình duyệt -> HID Usage ID
const DOM_TO_HID = {
  KeyA:0x04,KeyB:0x05,KeyC:0x06,KeyD:0x07,KeyE:0x08,KeyF:0x09,KeyG:0x0A,KeyH:0x0B,KeyI:0x0C,KeyJ:0x0D,
  KeyK:0x0E,KeyL:0x0F,KeyM:0x10,KeyN:0x11,KeyO:0x12,KeyP:0x13,KeyQ:0x14,KeyR:0x15,KeyS:0x16,KeyT:0x17,
  KeyU:0x18,KeyV:0x19,KeyW:0x1A,KeyX:0x1B,KeyY:0x1C,KeyZ:0x1D,Digit1:0x1E,Digit2:0x1F,Digit3:0x20,
  Digit4:0x21,Digit5:0x22,Digit6:0x23,Digit7:0x24,Digit8:0x25,Digit9:0x26,Digit0:0x27,Enter:0x28,
  Escape:0x29,Backspace:0x2A,Tab:0x2B,Space:0x2C,Minus:0x2D,Equal:0x2E,BracketLeft:0x2F,BracketRight:0x30,
  Backslash:0x31,Semicolon:0x33,Quote:0x34,Backquote:0x35,Comma:0x36,Period:0x37,Slash:0x38,CapsLock:0x39,
  F1:0x3A,F2:0x3B,F3:0x3C,F4:0x3D,F5:0x3E,F6:0x3F,F7:0x40,F8:0x41,F9:0x42,F10:0x43,F11:0x44,F12:0x45,
  Home:0x4A,PageUp:0x4B,Delete:0x4C,End:0x4D,PageDown:0x4E,ArrowRight:0x4F,ArrowLeft:0x50,ArrowDown:0x51,
  ArrowUp:0x52,ControlLeft:0xE0,ShiftLeft:0xE1,AltLeft:0xE2,MetaLeft:0xE3,ControlRight:0xE4,ShiftRight:0xE5
};
const HID_NAME_MAP = Object.fromEntries(M75_KEYS.map(k => [k.code, k.name]));

// ==================== 2. TRẠNG THÁI ỨNG DỤNG ====================
const state = {
  bridgeBase: localStorage.getItem('m75_bridge_url') || '',
  status: { mode: 'disconnected', name: 'XINMENG M75', battery: null, lan_url: location.origin },
  tab: 'lighting',
  stageView: 'live',
  light: { mode: 11, r: 124, g: 58, b: 237, colorful: true, brightness: 5, speed: 3, direction: 0, boost: true },
  sideLight: 0x20,
  fx: { enabled: false, effect: 'heartbeat', speed: 3, brightness: 5, primary: [230, 0, 255], secondary: [255, 0, 20], boost: true },
  fxLiveKeys: {},
  perKey: {}, // light_index -> [r,g,b]
  music: { enabled: false, foremode: 1, backmode: 10, back_brightness: 2, amplitude: 1.35, agc: true, source: 'monitor' },
  musicBands: new Array(19).fill(0),
  musicBeat: false,
  ambilightAvg: [124, 58, 237],
  selectedKeyIdx: 39, // W mặc định
  keymapLayer: 0,
  keymapTop: {}, // key_index -> action obj
  keymapFn: {},
  macros: [
    { name: 'Chào nhanh (GG)', steps: [
      { kind:0, code:0x0A, delay_ms:25 }, { kind:1, code:0x0A, delay_ms:25 },
      { kind:0, code:0x0A, delay_ms:25 }, { kind:1, code:0x0A, delay_ms:25 },
      { kind:0, code:0x28, delay_ms:20 }, { kind:1, code:0x28, delay_ms:20 },
    ]}
  ],
  selectedMacro: 0,
  recordingMacro: false,
  lastRecTs: 0,
  system: { disable_win: false, disable_alt_f4: false, disable_alt_tab: false, fn_toggle: false, sleep_time: 2, debounce_level: 1 },
  pro: {
    ambilight_enabled: false, ambilight_saturation: 1.4, ambilight_brightness: 4,
    wpm_glow_enabled: false, battery_guard_enabled: true, battery_guard_threshold: 20,
    auto_profile_enabled: false,
    app_rules: [
      { pattern: 'code', preset: 'dev_ide' },
      { pattern: 'steam', preset: 'fps_pro' },
      { pattern: 'spotify', preset: 'cyberpunk' },
    ],
  },
  // Live Telemetry
  heatmap: {}, // code -> count
  pressedCodes: new Set(),
  lastPressTs: {},
  chatterCount: 0,
  totalPresses: 0,
  recentKeyTs: [],
  peakWpm: 0,
  painting: false,
};

// Khởi tạo màu Per-Key ban đầu bằng Cyberpunk
M75_KEYS.forEach(k => { state.perKey[k.idx] = PRO_PRESETS[0].fn(k); });

// ==================== 3. LỚP GIAO TIẾP (LINUX HTTP/SSE + ANDROID NATIVE + BRIDGE) ====================
function hasAndroidDirect() {
  return typeof window.M75Android === 'object' && window.M75Android !== null;
}

function apiUrl(path) {
  if (state.bridgeBase) return state.bridgeBase.replace(/\/$/, '') + path;
  return path;
}

async function apiPost(path, payload) {
  // Nếu chạy trên Android APK và không trỏ PC Bridge -> ưu tiên gọi Native USB/2.4G OTG
  if (hasAndroidDirect() && !state.bridgeBase) {
    try {
      const raw = window.M75Android.dispatch(path, JSON.stringify(payload || {}));
      const res = JSON.parse(raw);
      if (res.ok) showToast(res.message || 'Đã áp dụng qua USB/2.4G Android');
      else showToast(res.error || 'Lỗi gửi lệnh Android', true);
      return res;
    } catch (e) {
      showToast('Lỗi Android Bridge: ' + e.message, true);
      return { ok: false, error: e.message };
    }
  }
  try {
    const r = await fetch(apiUrl(path), {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload || {}),
    });
    const res = await r.json();
    if (res.ok) showToast(res.message || 'Đã áp dụng');
    else showToast(res.error || 'Thao tác thất bại', true);
    return res;
  } catch (e) {
    showToast('Không kết nối được M75 Backend (chế độ xem trước)', true);
    return { ok: false, error: e.message };
  }
}

async function apiGet(path) {
  if (hasAndroidDirect() && !state.bridgeBase) {
    try { return JSON.parse(window.M75Android.dispatch(path, '{}')); }
    catch { return null; }
  }
  try {
    const r = await fetch(apiUrl(path));
    return await r.json();
  } catch { return null; }
}

// ==================== 4. KHỞI TẠO BÀN PHÍM 3D & GIAO DIỆN ====================
const keyEls = new Map(); // idx -> element
const keyByCode = new Map(); // hid code -> key def

function buildKeyboard() {
  const chassis = document.getElementById('kbChassis');
  M75_KEYS.forEach(k => {
    keyByCode.set(k.code, k);
    const el = document.createElement('button');
    el.type = 'button';
    el.className = 'keycap';
    el.dataset.idx = k.idx;
    el.dataset.code = k.code;
    // Quy đổi tọa độ chính xác từ XML (84..714 x 28..268) vào khung chassis 780x304
    const left = Math.round((k.x - 62) * 1.07);
    const top = Math.round((k.y - 6) * 1.03);
    const width = Math.round(k.w * 1.07 + 7);
    const height = Math.round(k.h * 1.03 + 9);
    el.style.left = left + 'px';
    el.style.top = top + 'px';
    el.style.width = width + 'px';
    el.style.height = height + 'px';
    el.setAttribute('aria-label', `Phím ${k.name}`);
    el.innerHTML = `<span class="k-lbl">${escHtml(k.name)}</span><span class="k-sub"></span>`;

    el.addEventListener('pointerdown', (ev) => {
      ev.preventDefault();
      if (state.stageView === 'perkey') {
        state.painting = true;
        paintKey(k.idx);
      } else {
        selectKey(k.idx);
      }
    });
    el.addEventListener('pointerenter', () => {
      if (state.painting && state.stageView === 'perkey') paintKey(k.idx);
    });

    chassis.appendChild(el);
    keyEls.set(k.idx, el);
  });

  window.addEventListener('pointerup', () => { state.painting = false; });
  scaleKeyboardToFit();
  window.addEventListener('resize', scaleKeyboardToFit);
}

function scaleKeyboardToFit() {
  const wrap = document.getElementById('kbWrap');
  const chassis = document.getElementById('kbChassis');
  const avail = wrap.clientWidth - 4;
  if (avail > 0 && avail < 780) {
    const sc = Math.max(0.42, avail / 780);
    chassis.style.transform = `scale(${sc})`;
    chassis.style.marginBottom = `${Math.round(304 * (sc - 1))}px`;
  } else {
    chassis.style.transform = '';
    chassis.style.marginBottom = '';
  }
}

function paintKey(idx) {
  const rgb = hexToRgb(document.getElementById('brushColor').value);
  state.perKey[idx] = rgb;
  applyKeyLed(idx, rgb[0], rgb[1], rgb[2], 0.88);
}

function selectKey(idx) {
  state.selectedKeyIdx = idx;
  keyEls.forEach((el, id) => el.classList.toggle('selected', id === idx));
  const k = M75_KEYS.find(x => x.idx === idx);
  if (!k) return;
  const layerMap = state.keymapLayer === 0 ? state.keymapTop : state.keymapFn;
  const cur = layerMap[idx];
  document.getElementById('selectedKeyLabel').textContent = `${k.name} (index ${k.idx} · ${state.keymapLayer ? 'Fn Layer' : 'Top Layer'})` + (cur ? ` → Đã đổi (${cur.label || cur.kind})` : ' → Mặc định');
  if (cur) {
    document.getElementById('selActionKind').value = cur.kind || 'default';
  } else {
    document.getElementById('selActionKind').value = 'default';
  }
  syncActionSubpanels();
}

const lastKeyPaint = new Map();
function applyKeyLed(idx, r, g, b, op = 0.72) {
  const el = keyEls.get(idx);
  if (!el) return;
  const a = Math.max(0, Math.min(1, op));
  const mr = (29 + (r - 29) * a * 0.72) | 0;
  const mg = (27 + (g - 27) * a * 0.72) | 0;
  const mb = (52 + (b - 52) * a * 0.72) | 0;
  const br = (55 + (r - 55) * a) | 0;
  const bg = (52 + (g - 52) * a) | 0;
  const bb = (85 + (b - 85) * a) | 0;
  const sig = `${mr},${mg},${mb}|${br},${bg},${bb}`;
  if (lastKeyPaint.get(idx) === sig) return;
  lastKeyPaint.set(idx, sig);
  el.style.backgroundColor = `rgb(${mr},${mg},${mb})`;
  el.style.borderColor = `rgb(${br},${bg},${bb})`;
}

// ==================== 5. VÒNG LẶP LED 3D SIÊU NHẸ (THROTTLE 12 FPS + DIRTY CACHE) ====================
const ECG_ORDER = [55, 56, 74, 92, 75, 57, 41, 24, 42, 59, 60];
let animT = 0;
let lastFrameTs = 0;
let lastSideSig = '';

function ledTick(ts) {
  requestAnimationFrame(ledTick);
  if (document.hidden) return;
  if (ts - lastFrameTs < 83) return; // 12 FPS -> giảm tải WebKit2GTK > 20 lần!
  const dt = Math.min(0.15, (ts - lastFrameTs) / 1000 || 0.083);
  lastFrameTs = ts;

  const spd = state.fx.enabled ? state.fx.speed : state.light.speed;
  animT += dt * (0.6 + spd * 0.45);
  const bright = state.light.brightness / 5;

  if (state.stageView === 'heatmap') {
    let maxH = 1;
    Object.values(state.heatmap).forEach(v => { if (v > maxH) maxH = v; });
    M75_KEYS.forEach(k => {
      const c = state.heatmap[k.code] || 0;
      if (c === 0) applyKeyLed(k.idx, 30, 28, 56, 0.2);
      else {
        const ratio = c / maxH;
        const [r, g, b] = lerpRGB([6, 182, 212], [244, 63, 94], ratio);
        applyKeyLed(k.idx, r, g, b, 0.45 + ratio * 0.55);
      }
    });
  } else if (state.stageView === 'perkey') {
    M75_KEYS.forEach(k => {
      const [r, g, b] = state.perKey[k.idx] || [0, 0, 0];
      applyKeyLed(k.idx, r, g, b, (r + g + b) > 0 ? 0.92 : 0.05);
    });
  } else if (state.fx.enabled) {
    renderJsFxPreview(animT);
  } else if (state.music.enabled) {
    M75_KEYS.forEach(k => {
      const bandVal = state.musicBands[Math.min(k.col, 18)] || 0;
      const litRows = Math.round((bandVal / 100) * 6);
      const rowFromBottom = 5 - k.row;
      if (litRows > rowFromBottom) {
        const [r, g, b] = hsvToRgb(((k.col * 22) + (state.musicBeat ? 35 : 0)) % 360, 1, 1);
        applyKeyLed(k.idx, r, g, b, 0.95);
      } else {
        applyKeyLed(k.idx, 20, 18, 42, 0.1);
      }
    });
  } else if (state.pro.ambilight_enabled) {
    const [r, g, b] = state.ambilightAvg;
    M75_KEYS.forEach(k => applyKeyLed(k.idx, r, g, b, 0.85));
  } else if (state.light.mode === 0 || bright <= 0.01) {
    M75_KEYS.forEach(k => applyKeyLed(k.idx, 0, 0, 0, 0));
  } else if (state.light.mode === 0x80) {
    M75_KEYS.forEach(k => {
      const [r, g, b] = state.perKey[k.idx] || [0, 0, 0];
      applyKeyLed(k.idx, r, g, b, (r + g + b) > 0 ? 0.92 * bright : 0.04);
    });
  } else {
    const m = state.light.mode;
    const base = [state.light.r, state.light.g, state.light.b];
    const dirSign = (state.light.direction === 1 || state.light.direction === 3) ? -1 : 1;
    M75_KEYS.forEach(k => {
      let rgb = base;
      let op = 0.82 * bright;
      if (m === 11 || m === 10 || m === 16 || m === 18) {
        const coord = (state.light.direction >= 2) ? k.row * 40 : k.col * 24;
        const hue = (coord + dirSign * animT * 45 + 3600) % 360;
        rgb = state.light.colorful ? hsvToRgb(hue, 0.95, 1) : scaleRGB(base, 0.45 + 0.55 * Math.sin(animT + coord * 0.04));
      } else if (m === 12) {
        const ang = Math.atan2(k.row - 2.5, k.col - 7) * 180 / Math.PI;
        rgb = hsvToRgb((ang + animT * 70 + 3600) % 360, 0.95, 1);
      } else if (m === 7 || m === 17) {
        const pulse = 0.2 + 0.8 * (0.5 + 0.5 * Math.sin(animT * 1.4));
        rgb = state.light.colorful ? hsvToRgb((animT * 25) % 360, 0.9, 1) : base;
        op = pulse * 0.85 * bright;
      } else if (m === 8 || m === 6) {
        rgb = hsvToRgb((animT * 35 + (m === 6 ? k.idx * 7 : 0)) % 360, 0.95, 1);
      } else if (m === 9 || m === 13 || m === 15) {
        const dist = Math.hypot(k.col - 7, (k.row - 2.5) * 1.6);
        const hue = (dist * 36 - animT * 60 + 3600) % 360;
        rgb = state.light.colorful ? hsvToRgb(hue, 0.95, 1) : base;
        op = (0.35 + 0.65 * Math.max(0, Math.sin(dist - animT * 2))) * bright;
      } else if (m === 4 || m === 5 || m === 19) {
        const v = Math.sin(animT * 2.2 + k.col * 1.7 + k.row * 3.1);
        rgb = state.light.colorful ? hsvToRgb((k.idx * 23 + animT * 30) % 360, 0.9, 1) : base;
        op = Math.max(0.08, v) * 0.85 * bright;
      }
      applyKeyLed(k.idx, rgb[0], rgb[1], rgb[2], op);
    });
  }
  updateSideLedPreview(animT);
}

function renderJsFxPreview(t) {
  const eff = state.fx.effect;
  const p = state.fx.primary;
  const s = state.fx.secondary;
  if (eff === 'heartbeat' || eff === 'wave_heartbeat_fast') {
    const ph = t % 3.6;
    const head = ph < 1.45 ? (ph / 1.45) * ECG_ORDER.length : ECG_ORDER.length;
    const fade = ph > 2.95 ? Math.max(0, 1 - (ph - 2.95) / 0.65) : 1;
    const hlv = ph < 1.35 ? 0 : ph < 1.55 ? (ph - 1.35) / 0.2 : ph < 2.0 ? 1 : ph < 2.3 ? 0.48 : ph < 2.95 ? 1 : fade;
    M75_KEYS.forEach(k => {
      const ei = ECG_ORDER.indexOf(k.idx);
      if (ei >= 0) {
        const iv = ph < 1.45 ? (head < ei ? 0 : head - ei < 1.8 ? 1 : 0.78) : (0.72 + 0.28 * hlv) * fade;
        applyKeyLed(k.idx, p[0], p[1], p[2], iv);
      } else if (HEART_KEYS_SET.has(k.idx)) {
        applyKeyLed(k.idx, s[0], s[1], s[2], hlv);
      } else {
        applyKeyLed(k.idx, 0, 0, 0, 0.02);
      }
    });
  } else if (eff === 'matrix') {
    M75_KEYS.forEach(k => {
      const drop = (t * (2 + (k.col % 4) * 0.5) + k.col * 1.7) % 8.5;
      const d = drop - k.row;
      if (d >= 0 && d < 0.9) applyKeyLed(k.idx, 190, 255, 200, 1);
      else if (d >= 0.9 && d < 4) applyKeyLed(k.idx, 0, 255, 50, (1 - (d - 0.9) / 3.1) * 0.9);
      else applyKeyLed(k.idx, 0, 20, 5, 0.12);
    });
  } else if (eff === 'fire') {
    M75_KEYS.forEach(k => {
      const h = (5 - k.row) / 5;
      const fl = 0.5 + 0.5 * Math.sin(k.col * 1.9 + t * 4.5 + k.row);
      const heat = Math.min(1, Math.max(0, h * 0.85 + fl * 0.45 - 0.15));
      const [r, g, b] = heat > 0.7 ? [255, 220, 40] : heat > 0.35 ? [255, 110, 0] : [200, 15, 0];
      applyKeyLed(k.idx, r, g, b, heat);
    });
  } else if (eff === 'police') {
    const ph = Math.floor(t * 7) % 8;
    const lOn = ph === 0 || ph === 2, rOn = ph === 4 || ph === 6;
    M75_KEYS.forEach(k => {
      if (k.col < 7) applyKeyLed(k.idx, 0, 80, 255, lOn ? 1 : 0.12);
      else if (k.col === 7) applyKeyLed(k.idx, 255, 255, 255, (lOn || rOn) ? 0.95 : 0.1);
      else applyKeyLed(k.idx, 255, 0, 20, rOn ? 1 : 0.12);
    });
  } else if (eff === 'cyber_scan' || eff === 'wave_cyber' || eff === 'wave_laser') {
    const pos = (Math.sin(t * 2.2) * 0.5 + 0.5) * 14;
    M75_KEYS.forEach(k => {
      const d1 = Math.max(0, 1 - Math.abs(k.col - pos) / 2.6);
      const d2 = Math.max(0, 1 - Math.abs(k.col - (14 - pos)) / 2.6);
      applyKeyLed(k.idx, Math.min(255, p[0] * d1 + s[0] * d2), Math.min(255, p[1] * d1 + s[1] * d2), Math.min(255, p[2] * d1 + s[2] * d2), Math.max(d1, d2, 0.08));
    });
  } else if (eff === 'ocean' || eff === 'wave_ocean') {
    M75_KEYS.forEach(k => {
      const w = 0.5 + 0.5 * Math.sin(Math.hypot(k.col - 7, (k.row - 2.5) * 1.5) * 1.3 - t * 4);
      applyKeyLed(k.idx, 20, 120 + w * 135, 220 + w * 35, 0.35 + w * 0.65);
    });
  } else if (eff === 'sakura') {
    M75_KEYS.forEach(k => {
      const v = 0.5 + 0.5 * Math.sin(k.col * 1.4 - k.row * 1.6 + t * 2.5);
      applyKeyLed(k.idx, v > 0.55 ? 255 : 90, v > 0.55 ? 185 : 20, v > 0.55 ? 225 : 70, v > 0.55 ? 0.95 : 0.35);
    });
  } else if (eff === 'aurora') {
    M75_KEYS.forEach(k => {
      const w = 0.5 + 0.5 * Math.sin(k.col * 0.35 + t * 1.5 + Math.sin(k.row - t));
      applyKeyLed(k.idx, 60 + (1 - w) * 130, 80 + w * 175, 190 + w * 65, 0.9);
    });
  } else if (eff === 'fireworks') {
    const bi = Math.floor(t * 0.85), lt = (t * 0.85) % 1;
    const cx = 2.5 + ((bi * 5 + 3) % 10), cy = 1 + ((bi * 3 + 1) % 3);
    const col = hsvToRgb((bi * 97) % 360, 1, 1);
    M75_KEYS.forEach(k => {
      const d = Math.hypot(k.col - cx, (k.row - cy) * 1.4);
      const ring = Math.max(0, 1 - Math.abs(d - lt * 9.5) / 1.8) * (1 - lt);
      applyKeyLed(k.idx, col[0], col[1], col[2], ring);
    });
  } else if (eff === 'meteor') {
    M75_KEYS.forEach(k => {
      const diag = k.col * 0.85 + k.row * 1.1;
      let best = 0;
      for (let m = 0; m < 3; m++) {
        const d = ((t * 6.5 + m * 6.3) % 22) - 2 - diag;
        if (d >= 0 && d < 4.5) best = Math.max(best, 1 - d / 4.5);
      }
      applyKeyLed(k.idx, best > 0.8 ? 255 : p[0], best > 0.8 ? 255 : p[1], best > 0.8 ? 255 : p[2], best);
    });
  } else {
    M75_KEYS.forEach(k => {
      const hue = (k.col * 22 + k.row * 18 - t * 130 + 3600) % 360;
      const [r, g, b] = hsvToRgb(hue, 1, 1);
      applyKeyLed(k.idx, r, g, b, 0.95);
    });
  }
}

function updateSideLedPreview(t) {
  const l = document.getElementById('sideLedLeft');
  const r = document.getElementById('sideLedRight');
  if (!l || !r) return;
  const sm = SIDE_LIGHT_MODES.find(x => x.id === state.sideLight) || SIDE_LIGHT_MODES[0];
  let bg = '#1E293B', op = '0.2';
  if (sm.color === 'off') {
    bg = '#1E293B'; op = '0.15';
  } else if (sm.id === 0x20 || sm.id === 0x28) {
    const h = Math.floor((t * 60) % 360 / 12) * 12;
    bg = `hsl(${h},100%,60%)`; op = '1';
  } else {
    bg = sm.color; op = '1';
  }
  const sig = bg + '|' + op;
  if (lastSideSig === sig) return;
  lastSideSig = sig;
  l.style.background = bg; r.style.background = bg;
  l.style.opacity = op; r.style.opacity = op;
}

// ==================== 6. DỰNG CÁC CONTROL UI ====================
function buildControls() {
  // 12 Live Studio FX Effects
  const fxg = document.getElementById('fxGrid');
  LIVE_FX_LIST.forEach(fx => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'fx-chip' + (state.fx.enabled && state.fx.effect === fx.id ? ' active' : '');
    b.dataset.fx = fx.id;
    b.innerHTML = `<div class="fx-bar" style="background:${fx.grad}"></div><div class="fx-name">${fx.name}</div><div class="fx-sub">${fx.sub}</div>${fx.badge ? `<span class="fx-badge">${fx.badge}</span>` : ''}`;
    b.addEventListener('click', () => {
      state.fx.effect = fx.id;
      state.fx.enabled = true;
      state.fx.brightness = state.light.brightness || 5;
      state.fx.boost = !!state.light.boost;
      state.music.enabled = false;
      state.pro.ambilight_enabled = false;
      state.stageView = 'live';
      syncStageViewBtns();
      syncMusicBtn();
      document.getElementById('chkAmbilight').checked = false;
      syncFxUI();
      sendFx();
    });
    fxg.appendChild(b);
  });

  // 10 Side Light Bar Modes (LED chạy dọc 2 bên)
  const slg = document.getElementById('sideLightGrid');
  SIDE_LIGHT_MODES.forEach(sm => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'side-chip' + (state.sideLight === sm.id ? ' active' : '');
    b.dataset.side = sm.id;
    b.innerHTML = `<span class="side-dot" style="background:${sm.swatch}"></span><span>${sm.name}</span>`;
    b.addEventListener('click', () => {
      state.sideLight = sm.id;
      syncSideLightUI();
      apiPost('/api/side-light', { mode: sm.id });
    });
    slg.appendChild(b);
  });

  // 20 Lighting Modes
  const mg = document.getElementById('modeGrid');
  LIGHT_MODES.forEach(m => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'mode-chip' + (m.id === state.light.mode ? ' active' : '');
    b.dataset.mode = m.id;
    b.innerHTML = `<span>${m.name}</span><span class="mode-num">#${m.id}</span>`;
    b.addEventListener('click', () => {
      state.light.mode = m.id;
      state.stageView = 'live';
      syncStageViewBtns();
      syncLightUI();
      sendLight();
    });
    mg.appendChild(b);
  });

  // Swatches
  const swBox = document.getElementById('mainSwatches');
  QUICK_SWATCHES.forEach(hex => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'swatch';
    b.style.background = hex;
    b.style.color = hex;
    b.setAttribute('aria-label', `Chọn màu ${hex}`);
    b.addEventListener('click', () => {
      const [r, g, b2] = hexToRgb(hex);
      state.light.r = r; state.light.g = g; state.light.b = b2;
      state.light.colorful = false;
      syncLightUI();
      sendLight();
    });
    swBox.appendChild(b);
  });

  // Pro Per-Key Presets
  const pg = document.getElementById('presetGrid');
  PRO_PRESETS.forEach(p => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'preset-btn';
    b.innerHTML = `<div class="preset-swatch" style="background:${p.grad}"></div><div class="preset-name">${p.name}</div><div class="preset-sub">${p.sub}</div>`;
    b.addEventListener('click', () => {
      M75_KEYS.forEach(k => { state.perKey[k.idx] = p.fn(k); });
      state.light.mode = 0x80;
      state.stageView = 'perkey';
      syncStageViewBtns();
      uploadPerKey();
    });
    pg.appendChild(b);
  });

  // 19 Spectrum bars
  const sb = document.getElementById('spectrumBox');
  for (let i = 0; i < 19; i++) {
    const bar = document.createElement('div');
    bar.className = 'spec-bar';
    bar.id = 'specBar' + i;
    sb.appendChild(bar);
  }

  // Target key dropdown for Key Remap
  const selTarget = document.getElementById('selTargetKey');
  M75_KEYS.forEach(k => {
    const o = document.createElement('option');
    o.value = k.code;
    o.textContent = `${k.name} (0x${k.code.toString(16).toUpperCase().padStart(2,'0')})`;
    selTarget.appendChild(o);
  });
}

function syncLightUI() {
  document.querySelectorAll('#modeGrid .mode-chip').forEach(el => {
    el.classList.toggle('active', Number(el.dataset.mode) === state.light.mode);
  });
  const mObj = LIGHT_MODES.find(m => m.id === state.light.mode);
  document.getElementById('activeModeTag').textContent = mObj ? mObj.name : (state.light.mode === 0x80 ? 'Per-Key' : 'Custom');
  const hex = rgbToHex(state.light.r, state.light.g, state.light.b);
  document.getElementById('mainColorPicker').value = hex;
  document.getElementById('hexColorVal').textContent = hex.toUpperCase();
  document.getElementById('chkColorful').checked = !!state.light.colorful;
  document.getElementById('chkBrightBoost').checked = !!state.light.boost;
  document.getElementById('rngBrightness').value = state.light.brightness;
  document.getElementById('valBrightness').textContent = `${state.light.brightness} / 5`;
  document.getElementById('rngSpeed').value = state.light.speed;
  document.getElementById('valSpeed').textContent = `${state.light.speed} / 5`;
  document.querySelectorAll('#dirGroup .seg-btn').forEach(el => {
    el.classList.toggle('active', Number(el.dataset.dir) === state.light.direction);
  });
  syncFxUI();
  syncSideLightUI();
}

function syncFxUI() {
  document.querySelectorAll('#fxGrid .fx-chip').forEach(el => {
    el.classList.toggle('active', state.fx.enabled && el.dataset.fx === state.fx.effect);
  });
  const cur = LIVE_FX_LIST.find(x => x.id === state.fx.effect);
  document.getElementById('fxActiveTag').textContent = state.fx.enabled ? (cur ? cur.name : state.fx.effect) : 'Đang tắt';
  const btn = document.getElementById('btnToggleFx');
  btn.textContent = state.fx.enabled ? 'Dừng Live FX' : 'Bật Live FX';
  btn.classList.toggle('btn-primary', state.fx.enabled);
  btn.classList.toggle('btn-accent', !state.fx.enabled);
  document.getElementById('fxPrimaryColor').value = rgbToHex(state.fx.primary[0], state.fx.primary[1], state.fx.primary[2]);
  document.getElementById('fxSecondaryColor').value = rgbToHex(state.fx.secondary[0], state.fx.secondary[1], state.fx.secondary[2]);
  document.getElementById('rngFxSpeed').value = state.fx.speed;
  document.getElementById('valFxSpeed').textContent = `${state.fx.speed} / 5`;
}

function syncSideLightUI() {
  document.querySelectorAll('#sideLightGrid .side-chip').forEach(el => {
    el.classList.toggle('active', Number(el.dataset.side) === state.sideLight);
  });
  const cur = SIDE_LIGHT_MODES.find(x => x.id === state.sideLight);
  document.getElementById('sideLightTag').textContent = cur ? cur.name : 'Chảy dọc RGB';
}

function syncStageViewBtns() {
  document.querySelectorAll('#stageViewToggle .seg-btn').forEach(b => {
    b.classList.toggle('active', b.dataset.stage === state.stageView);
  });
  const hints = {
    live: 'Đang hiển thị hiệu ứng LED thời gian thực — bấm phím để chọn đổi chức năng',
    perkey: 'Chế độ Sơn từng phím — chạm hoặc kéo rê qua các phím để tô màu Per-Key RGB',
    heatmap: 'Bản đồ nhiệt — gõ thử trên bàn phím để xem tần suất phím bấm',
  };
  document.getElementById('stageHint').textContent = hints[state.stageView] || '';
}

function syncActionSubpanels() {
  const kind = document.getElementById('selActionKind').value;
  document.getElementById('actPanelKey').hidden = kind !== 'key';
  document.getElementById('actPanelMedia').hidden = kind !== 'media';
  document.getElementById('actPanelMouse').hidden = kind !== 'mouse';
  document.getElementById('actPanelMacro').hidden = kind !== 'macro';
}

function renderMacros() {
  const list = document.getElementById('macroList');
  const selSlot = document.getElementById('selMacroSlot');
  list.innerHTML = '';
  selSlot.innerHTML = '';
  state.macros.forEach((m, i) => {
    const row = document.createElement('div');
    row.className = 'list-item' + (i === state.selectedMacro ? ' active' : '');
    row.innerHTML = `<span><strong>#${i + 1} ${escHtml(m.name)}</strong></span><span style="color:var(--color-fg-muted)">${m.steps.length} bước</span>`;
    row.style.cursor = 'pointer';
    row.addEventListener('click', () => { state.selectedMacro = i; renderMacros(); });
    list.appendChild(row);

    const opt = document.createElement('option');
    opt.value = i;
    opt.textContent = `#${i + 1} ${m.name}`;
    selSlot.appendChild(opt);
  });

  const cur = state.macros[state.selectedMacro];
  document.getElementById('inpMacroName').value = cur ? cur.name : '';
  const box = document.getElementById('macroStepsBox');
  box.innerHTML = '';
  if (!cur || !cur.steps.length) {
    box.innerHTML = `<div class="card-desc" style="padding:8px;">Chưa có bước nào — bấm "Ghi phím" rồi gõ tổ hợp muốn ghi.</div>`;
    return;
  }
  cur.steps.forEach((st, si) => {
    const d = document.createElement('div');
    d.className = 'list-item';
    const act = st.kind === 0 ? 'Nhấn' : st.kind === 1 ? 'Nhả' : st.kind === 2 ? 'Chuột↓' : 'Chuột↑';
    const kname = HID_NAME_MAP[st.code] || `0x${st.code.toString(16).toUpperCase()}`;
    d.innerHTML = `<span>${si + 1}. <strong>${act} ${escHtml(kname)}</strong> · trễ ${st.delay_ms}ms</span><button class="btn btn-icon" style="min-height:36px;min-width:36px;padding:0;" aria-label="Xóa bước" data-del-step="${si}"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg></button>`;
    d.querySelector('[data-del-step]').addEventListener('click', () => {
      cur.steps.splice(si, 1);
      renderMacros();
    });
    box.appendChild(d);
  });
}

function renderAppRules() {
  const box = document.getElementById('appRulesList');
  box.innerHTML = '';
  state.pro.app_rules.forEach((r, idx) => {
    const row = document.createElement('div');
    row.className = 'list-item';
    row.innerHTML = `<span>App chứa <strong>"${escHtml(r.pattern)}"</strong> → <span style="color:var(--color-cyan)">${escHtml(r.preset)}</span></span><button class="btn btn-icon" style="min-height:36px;min-width:36px;padding:0;" aria-label="Xóa quy tắc"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg></button>`;
    row.querySelector('button').addEventListener('click', () => {
      state.pro.app_rules.splice(idx, 1);
      renderAppRules();
      sendPro();
    });
    box.appendChild(row);
  });
}

function refreshRemapDots() {
  const map = state.keymapLayer === 0 ? state.keymapTop : state.keymapFn;
  keyEls.forEach((el, idx) => {
    const act = map[idx];
    el.classList.toggle('remapped', !!act && act.kind !== 'default');
    const sub = el.querySelector('.k-sub');
    if (sub) sub.textContent = (act && act.kind !== 'default') ? (act.short || act.kind) : '';
  });
}

// ==================== 7. GỬI LỆNH ĐẾN PHẦN CỨNG ====================
let lightDebounce = null;
function sendLight(immediate = false) {
  const fn = () => {
    state.music.enabled = false;
    state.fx.enabled = false;
    state.pro.ambilight_enabled = false;
    syncMusicBtn();
    syncFxUI();
    document.getElementById('chkAmbilight').checked = false;
    apiPost('/api/light', state.light);
  };
  clearTimeout(lightDebounce);
  if (immediate) fn();
  else lightDebounce = setTimeout(fn, 90);
}

function sendFx(extra = {}) {
  apiPost('/api/fx', { ...state.fx, ...extra });
}

function uploadPerKey() {
  const keys = M75_KEYS.map(k => {
    const [r, g, b] = state.perKey[k.idx] || [0, 0, 0];
    return { idx: k.idx, r, g, b };
  });
  state.fx.enabled = false;
  state.light.mode = 0x80;
  syncLightUI();
  apiPost('/api/user-light', { brightness: state.light.brightness, boost: !!state.light.boost, keys });
}

function sendMusic() {
  syncMusicBtn();
  apiPost('/api/music', state.music);
}

function syncMusicBtn() {
  const btn = document.getElementById('btnToggleMusic');
  btn.textContent = state.music.enabled ? 'Dừng nhảy theo nhạc' : 'Bật nhảy theo nhạc';
  btn.classList.toggle('btn-primary', state.music.enabled);
  btn.classList.toggle('btn-accent', !state.music.enabled);
  document.getElementById('navMusicBadge').hidden = !state.music.enabled;
}

function sendPro() {
  apiPost('/api/pro', state.pro);
}

// ==================== 8. GẮN SỰ KIỆN TƯƠNG TÁC ====================
function bindEvents() {
  // Navigation tabs (Desktop + Mobile)
  const TITLES = {
    lighting: 'Đèn RGB & Per-Key Studio',
    music: 'Nhảy Theo Nhạc (19-Band FFT)',
    keymap: 'Đổi Phím & Macro Onboard',
    pro: 'Pro Studio — Ambilight, WPM & Auto-Profile',
    settings: 'Cài Đặt Hệ Thống & Kết Nối Điện Thoại',
  };
  document.querySelectorAll('[data-tab]').forEach(btn => {
    btn.addEventListener('click', () => {
      const t = btn.dataset.tab;
      state.tab = t;
      document.getElementById('pageTitle').textContent = TITLES[t] || 'M75 Studio';
      document.querySelectorAll('[data-tab]').forEach(b => {
        const active = b.dataset.tab === t;
        b.classList.toggle('active', active);
        if (b.getAttribute('role') === 'tab') b.setAttribute('aria-selected', String(active));
      });
      document.querySelectorAll('.tab-panel').forEach(p => {
        p.classList.toggle('active', p.id === 'tab-' + t);
      });
    });
  });

  // Stage mode toggle
  document.querySelectorAll('#stageViewToggle .seg-btn').forEach(b => {
    b.addEventListener('click', () => {
      state.stageView = b.dataset.stage;
      syncStageViewBtns();
    });
  });

  // Lighting controls
  document.getElementById('mainColorPicker').addEventListener('input', (e) => {
    const [r, g, b] = hexToRgb(e.target.value);
    state.light.r = r; state.light.g = g; state.light.b = b;
    state.light.colorful = false;
    syncLightUI();
    sendLight();
  });
  document.getElementById('chkColorful').addEventListener('change', (e) => {
    state.light.colorful = e.target.checked;
    sendLight();
  });
  document.getElementById('chkBrightBoost').addEventListener('change', (e) => {
    state.light.boost = e.target.checked;
    state.fx.boost = e.target.checked;
    if (state.fx.enabled) sendFx();
    else sendLight();
  });
  document.getElementById('rngBrightness').addEventListener('input', (e) => {
    state.light.brightness = Number(e.target.value);
    state.fx.brightness = Math.max(1, state.light.brightness);
    syncLightUI();
    if (state.fx.enabled) sendFx();
    else sendLight();
  });

  // Live Studio FX controls
  document.getElementById('btnToggleFx').addEventListener('click', () => {
    state.fx.enabled = !state.fx.enabled;
    if (state.fx.enabled) {
      state.music.enabled = false;
      state.pro.ambilight_enabled = false;
      state.stageView = 'live';
      syncStageViewBtns();
      syncMusicBtn();
      document.getElementById('chkAmbilight').checked = false;
    }
    syncFxUI();
    sendFx();
  });
  document.getElementById('fxPrimaryColor').addEventListener('input', (e) => {
    state.fx.primary = hexToRgb(e.target.value);
    if (state.fx.enabled) sendFx();
  });
  document.getElementById('fxSecondaryColor').addEventListener('input', (e) => {
    state.fx.secondary = hexToRgb(e.target.value);
    if (state.fx.enabled) sendFx();
  });
  document.getElementById('rngFxSpeed').addEventListener('input', (e) => {
    state.fx.speed = Number(e.target.value);
    syncFxUI();
    if (state.fx.enabled) sendFx();
  });
  document.getElementById('btnSaveStaticHeart').addEventListener('click', () => {
    state.fx.enabled = false;
    state.light.mode = 0x80;
    M75_KEYS.forEach(k => {
      state.perKey[k.idx] = HEART_KEYS_SET.has(k.idx) ? [...state.fx.secondary] : ECG_KEYS_SET.has(k.idx) ? [...state.fx.primary] : [0, 0, 0];
    });
    syncLightUI();
    sendFx({ save_static: true, enabled: false });
  });
  document.getElementById('rngSpeed').addEventListener('input', (e) => {
    state.light.speed = Number(e.target.value);
    syncLightUI();
    sendLight();
  });
  document.querySelectorAll('#dirGroup .seg-btn').forEach(b => {
    b.addEventListener('click', () => {
      state.light.direction = Number(b.dataset.dir);
      syncLightUI();
      sendLight();
    });
  });
  document.getElementById('btnApplyLight').addEventListener('click', () => sendLight(true));
  document.getElementById('btnLedOff').addEventListener('click', () => {
    state.light.mode = 0;
    syncLightUI();
    sendLight(true);
  });

  // Per-Key Zone helpers
  document.querySelectorAll('#zoneButtons .seg-btn').forEach(b => {
    b.addEventListener('click', () => {
      const z = b.dataset.zone;
      const rgb = z === 'clear' ? [0, 0, 0] : hexToRgb(document.getElementById('brushColor').value);
      state.stageView = 'perkey';
      syncStageViewBtns();
      M75_KEYS.forEach(k => {
        const hit =
          z === 'all' || z === 'clear' ||
          (z === 'wasd' && ['W','A','S','D'].includes(k.name)) ||
          (z === 'arrows' && ['↑','↓','←','→'].includes(k.name)) ||
          (z === 'frow' && k.row === 0) ||
          (z === 'mods' && ['Esc','Tab','Caps','Shift_L','Shift_R','Ctrl','Ctrl_R','Win','Alt','Fn','Enter','Bksp','Space'].includes(k.name));
        if (hit) state.perKey[k.idx] = rgb;
      });
    });
  });
  document.getElementById('btnUploadPerKey').addEventListener('click', uploadPerKey);

  // Music controls
  document.getElementById('btnToggleMusic').addEventListener('click', () => {
    state.music.enabled = !state.music.enabled;
    if (state.music.enabled) {
      state.stageView = 'live';
      syncStageViewBtns();
    }
    sendMusic();
  });
  document.getElementById('selMusicFore').addEventListener('change', (e) => { state.music.foremode = Number(e.target.value); if (state.music.enabled) sendMusic(); });
  document.getElementById('selMusicBack').addEventListener('change', (e) => { state.music.backmode = Number(e.target.value); if (state.music.enabled) sendMusic(); });
  document.getElementById('rngMusicAmp').addEventListener('input', (e) => {
    state.music.amplitude = Number(e.target.value);
    document.getElementById('valMusicAmp').textContent = state.music.amplitude.toFixed(2) + 'x';
    if (state.music.enabled) sendMusic();
  });
  document.getElementById('rngMusicBgBright').addEventListener('input', (e) => {
    state.music.back_brightness = Number(e.target.value);
    document.getElementById('valMusicBgBright').textContent = `${state.music.back_brightness} / 5`;
    if (state.music.enabled) sendMusic();
  });
  document.getElementById('chkMusicAgc').addEventListener('change', (e) => { state.music.agc = e.target.checked; if (state.music.enabled) sendMusic(); });
  document.querySelectorAll('#musicSourceGroup .seg-btn').forEach(b => {
    b.addEventListener('click', () => {
      state.music.source = b.dataset.src;
      document.querySelectorAll('#musicSourceGroup .seg-btn').forEach(x => x.classList.toggle('active', x === b));
      if (state.music.enabled) sendMusic();
    });
  });

  // Keymap controls
  document.querySelectorAll('#layerGroup .seg-btn').forEach(b => {
    b.addEventListener('click', () => {
      state.keymapLayer = Number(b.dataset.layer);
      document.querySelectorAll('#layerGroup .seg-btn').forEach(x => x.classList.toggle('active', x === b));
      refreshRemapDots();
      selectKey(state.selectedKeyIdx);
    });
  });
  document.getElementById('selActionKind').addEventListener('change', syncActionSubpanels);
  document.querySelectorAll('#modChecks .seg-btn').forEach(b => {
    b.addEventListener('click', () => b.classList.toggle('active'));
  });
  document.getElementById('btnApplyKey').addEventListener('click', () => {
    const k = M75_KEYS.find(x => x.idx === state.selectedKeyIdx);
    if (!k) return showToast('Hãy chọn 1 phím trên bàn phím ảo trước', true);
    const kind = document.getElementById('selActionKind').value;
    const act = { kind, default_code: k.code, key_index: k.idx, fn_layer: state.keymapLayer === 1 };
    if (kind === 'key') {
      let mod = 0;
      document.querySelectorAll('#modChecks .seg-btn.active').forEach(b => { mod |= Number(b.dataset.mod); });
      act.modifiers = mod;
      act.hid_code = Number(document.getElementById('selTargetKey').value);
      act.short = (mod ? '+ ' : '') + (HID_NAME_MAP[act.hid_code] || 'Key');
      act.label = act.short;
    } else if (kind === 'media') {
      const [lo, hi] = document.getElementById('selMediaAction').value.split(',').map(Number);
      act.usage_lo = lo; act.usage_hi = hi; act.short = 'Media'; act.label = 'Media';
    } else if (kind === 'mouse') {
      const [sub, val] = document.getElementById('selMouseAction').value.split(',').map(Number);
      act.sub = sub; act.val = val; act.short = 'Mouse'; act.label = 'Mouse';
    } else if (kind === 'macro') {
      act.macro_index = Number(document.getElementById('selMacroSlot').value || 0);
      act.play_mode = Number(document.getElementById('selMacroMode').value || 0);
      act.repeats = 1; act.short = `M${act.macro_index + 1}`; act.label = act.short;
    } else if (kind === 'disable') {
      act.short = 'OFF'; act.label = 'Disable';
    }

    const layerMap = state.keymapLayer === 0 ? state.keymapTop : state.keymapFn;
    if (kind === 'default') delete layerMap[k.idx];
    else layerMap[k.idx] = act;
    act.all_overrides = Object.values(layerMap);
    refreshRemapDots();
    selectKey(k.idx);
    apiPost('/api/keymap/single', act);
  });
  document.getElementById('btnResetLayer').addEventListener('click', () => {
    if (state.keymapLayer === 0) state.keymapTop = {}; else state.keymapFn = {};
    refreshRemapDots();
    apiPost('/api/keymap/full', { fn_layer: state.keymapLayer === 1, overrides: [] });
  });

  // Macro controls
  document.getElementById('btnNewMacro').addEventListener('click', () => {
    state.macros.push({ name: `Macro ${state.macros.length + 1}`, steps: [] });
    state.selectedMacro = state.macros.length - 1;
    renderMacros();
  });
  document.getElementById('inpMacroName').addEventListener('input', (e) => {
    if (state.macros[state.selectedMacro]) {
      state.macros[state.selectedMacro].name = e.target.value || 'Macro';
      renderMacros();
    }
  });
  document.getElementById('btnDelMacro').addEventListener('click', () => {
    if (state.macros.length <= 1) return showToast('Cần giữ tối thiểu 1 slot Macro', true);
    state.macros.splice(state.selectedMacro, 1);
    state.selectedMacro = Math.max(0, state.selectedMacro - 1);
    renderMacros();
  });
  document.getElementById('btnRecordMacro').addEventListener('click', () => {
    state.recordingMacro = !state.recordingMacro;
    state.lastRecTs = performance.now();
    const btn = document.getElementById('btnRecordMacro');
    btn.textContent = state.recordingMacro ? 'Dừng ghi (Đang ghi...)' : 'Ghi phím';
    if (state.recordingMacro) showToast('Hãy gõ các phím muốn ghi vào Macro');
  });
  document.getElementById('btnUploadMacros').addEventListener('click', () => {
    apiPost('/api/macros', { macros: state.macros });
  });

  // Pro Studio controls
  document.getElementById('chkAmbilight').addEventListener('change', (e) => {
    state.pro.ambilight_enabled = e.target.checked;
    if (e.target.checked) { state.music.enabled = false; syncMusicBtn(); state.stageView = 'live'; syncStageViewBtns(); }
    sendPro();
  });
  document.getElementById('rngAmbiSat').addEventListener('input', (e) => {
    state.pro.ambilight_saturation = Number(e.target.value);
    document.getElementById('valAmbiSat').textContent = state.pro.ambilight_saturation.toFixed(1) + 'x';
    sendPro();
  });
  document.getElementById('chkWpmGlow').addEventListener('change', (e) => { state.pro.wpm_glow_enabled = e.target.checked; sendPro(); });
  document.getElementById('chkBatGuard').addEventListener('change', (e) => { state.pro.battery_guard_enabled = e.target.checked; sendPro(); });
  document.getElementById('rngBatThresh').addEventListener('input', (e) => {
    state.pro.battery_guard_threshold = Number(e.target.value);
    document.getElementById('valBatThresh').textContent = state.pro.battery_guard_threshold + '%';
    sendPro();
  });
  document.getElementById('chkAutoProfile').addEventListener('change', (e) => { state.pro.auto_profile_enabled = e.target.checked; sendPro(); });
  document.getElementById('btnAddRule').addEventListener('click', () => {
    const pat = document.getElementById('inpRulePattern').value.trim();
    const preset = document.getElementById('selRulePreset').value;
    if (!pat) return showToast('Nhập từ khóa tên ứng dụng trước', true);
    state.pro.app_rules.push({ pattern: pat, preset });
    document.getElementById('inpRulePattern').value = '';
    renderAppRules();
    sendPro();
  });
  document.getElementById('btnResetTelemetry').addEventListener('click', () => {
    state.heatmap = {}; state.chatterCount = 0; state.totalPresses = 0; state.peakWpm = 0; state.recentKeyTs = [];
    updateTelemetryStats();
  });

  // System settings
  const DEBOUNCE_DESC = ['Wired ~2-3ms · 2.4G ~5-6ms', 'Wired ~5-6ms · 2.4G ~7-9ms', 'Wired ~8-9ms · 2.4G ~10-12ms', 'Wired ~13-14ms · 2.4G ~15-17ms', 'Wired ~17-18ms · 2.4G ~19-21ms'];
  document.getElementById('selDebounce').addEventListener('change', (e) => {
    const v = Number(e.target.value);
    state.system.debounce_level = v;
    document.getElementById('debounceNote').textContent = DEBOUNCE_DESC[v] || '';
  });
  document.getElementById('btnApplySystem').addEventListener('click', () => {
    state.system = {
      disable_win: document.getElementById('chkNoWin').checked,
      disable_alt_f4: document.getElementById('chkNoAltF4').checked,
      disable_alt_tab: document.getElementById('chkNoAltTab').checked,
      fn_toggle: document.getElementById('chkFnToggle').checked,
      sleep_time: Number(document.getElementById('selSleep').value),
      debounce_level: Number(document.getElementById('selDebounce').value),
    };
    apiPost('/api/system', state.system);
  });
  document.getElementById('btnFactoryReset').addEventListener('click', () => {
    if (confirm('Khôi phục cài đặt gốc bàn phím XINMENG M75? Mọi keymap & macro onboard sẽ bị xóa.')) {
      apiPost('/api/reset', {});
    }
  });

  // Rescan, Save, Export/Import, QR Modal & Bridge
  const doRescan = async () => {
    const st = await apiPost('/api/detect', {});
    if (st && st.mode) updateDeviceStatus(st);
  };
  document.getElementById('btnRescanSide').addEventListener('click', doRescan);
  document.getElementById('btnRescanTop').addEventListener('click', doRescan);

  document.getElementById('btnSaveAll').addEventListener('click', saveStateToDisk);
  document.getElementById('btnExportJson').addEventListener('click', () => {
    const blob = new Blob([JSON.stringify(serializeState(), null, 2)], { type: 'application/json' });
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = 'm75-studio-profile.json';
    a.click();
  });
  document.getElementById('btnImportJson').addEventListener('click', () => document.getElementById('fileImportJson').click());
  document.getElementById('fileImportJson').addEventListener('change', (e) => {
    const f = e.target.files[0];
    if (!f) return;
    f.text().then(txt => {
      try {
        applyLoadedState(JSON.parse(txt));
        saveStateToDisk();
        showToast('Đã nhập Profile JSON thành công');
      } catch { showToast('Tệp JSON không hợp lệ', true); }
    });
  });

  // QR Modal
  const qrDlg = document.getElementById('qrDialog');
  document.getElementById('btnMobileQr').addEventListener('click', () => qrDlg.showModal());
  document.getElementById('btnCloseQrModal').addEventListener('click', () => qrDlg.close());
  document.getElementById('btnCopyLan').addEventListener('click', () => {
    navigator.clipboard?.writeText(document.getElementById('inpLanUrl').value);
    showToast('Đã sao chép địa chỉ LAN cho điện thoại');
  });
  document.getElementById('inpRemoteHost').value = state.bridgeBase;
  document.getElementById('btnConnectBridge').addEventListener('click', () => {
    state.bridgeBase = document.getElementById('inpRemoteHost').value.trim();
    localStorage.setItem('m75_bridge_url', state.bridgeBase);
    showToast(state.bridgeBase ? 'Đã kết nối PC Bridge: ' + state.bridgeBase : 'Đã chuyển về chế độ cục bộ');
    pollStatus();
    connectSSE();
  });

  // Live Keyboard Events (Key Tester, Chatter Detector, WPM, Macro Recorder)
  window.addEventListener('keydown', (ev) => {
    const hid = DOM_TO_HID[ev.code];
    if (!hid) return;
    const k = keyByCode.get(hid);
    if (k && keyEls.has(k.idx)) keyEls.get(k.idx).classList.add('pressed');

    if (state.recordingMacro && !ev.repeat) {
      ev.preventDefault();
      const now = performance.now();
      const dt = Math.max(10, Math.min(5000, Math.round(now - state.lastRecTs)));
      state.lastRecTs = now;
      state.macros[state.selectedMacro].steps.push({ kind: 0, code: hid, delay_ms: dt });
      renderMacros();
      return;
    }

    if (!ev.repeat) {
      const now = performance.now();
      if (state.lastPressTs[hid] && (now - state.lastPressTs[hid]) < 32) {
        state.chatterCount++;
        document.getElementById('statChatterDetail').textContent = `Cảnh báo chatter phím ${k ? k.name : hid} (${Math.round(now - state.lastPressTs[hid])}ms)`;
      }
      state.lastPressTs[hid] = now;
      state.pressedCodes.add(hid);
      state.totalPresses++;
      state.heatmap[hid] = (state.heatmap[hid] || 0) + 1;
      state.recentKeyTs.push(now);
      updateTelemetryStats();
    }
  });

  window.addEventListener('keyup', (ev) => {
    const hid = DOM_TO_HID[ev.code];
    if (!hid) return;
    const k = keyByCode.get(hid);
    if (k && keyEls.has(k.idx)) keyEls.get(k.idx).classList.remove('pressed');
    state.pressedCodes.delete(hid);

    if (state.recordingMacro) {
      ev.preventDefault();
      const now = performance.now();
      const dt = Math.max(10, Math.min(5000, Math.round(now - state.lastRecTs)));
      state.lastRecTs = now;
      state.macros[state.selectedMacro].steps.push({ kind: 1, code: hid, delay_ms: dt });
      renderMacros();
    }
  });
}

let lastWpmPush = 0;
function updateTelemetryStats() {
  const now = performance.now();
  state.recentKeyTs = state.recentKeyTs.filter(t => now - t <= 10000);
  const wpm = Math.round((state.recentKeyTs.length / 5) * 6);
  if (wpm > state.peakWpm) state.peakWpm = wpm;
  document.getElementById('statWpm').innerHTML = `${wpm} <span style="font-size:13px;color:var(--color-fg-muted);">WPM</span>`;
  document.getElementById('statPeakWpm').textContent = state.peakWpm;
  document.getElementById('statKeyCount').textContent = state.totalPresses;
  document.getElementById('statNkro').textContent = state.pressedCodes.size;
  document.getElementById('statChatter').textContent = state.chatterCount;

  if (state.pro.wpm_glow_enabled && now - lastWpmPush > 400) {
    lastWpmPush = now;
    apiPost('/api/pro', { current_wpm: wpm });
  }
}

// ==================== 9. TRẠNG THÁI THIẾT BỊ & SSE TELEMETRY ====================
function updateDeviceStatus(st) {
  if (!st) return;
  state.status = st;
  const dot = document.getElementById('sideDot');
  const pill = document.getElementById('connPill');
  const ptxt = document.getElementById('connPillText');
  const sideLbl = document.getElementById('sideConnLabel');
  const alert = document.getElementById('alertBanner');
  const alertTxt = document.getElementById('alertText');
  const alertBtn = document.getElementById('alertActionBtn');

  dot.className = 'status-dot';
  pill.className = 'pill';
  alert.className = 'alert-banner';

  if (st.mode === 'usb') {
    dot.classList.add('online'); pill.classList.add('usb');
    ptxt.textContent = 'USB Có dây · M75'; sideLbl.textContent = 'USB Có dây (64B)';
  } else if (st.mode === '2.4g') {
    dot.classList.add('online'); pill.classList.add('rf24');
    ptxt.textContent = '2.4GHz Wireless · M75'; sideLbl.textContent = '2.4GHz Dongle';
  } else if (st.mode === 'bluetooth') {
    dot.classList.add('bt'); pill.classList.add('bt');
    ptxt.textContent = 'Bluetooth · M75'; sideLbl.textContent = 'Bluetooth (Chỉ đọc pin)';
    alert.className = 'alert-banner show info';
    alertTxt.innerHTML = '<strong>Đã nhận diện M75 qua Bluetooth:</strong> Firmware gốc XINMENG không mở kênh ghi cấu hình qua Bluetooth (giống app Windows). Cắm cáp USB hoặc Dongle 2.4GHz (hoặc dùng PC Bridge trên điện thoại) để chỉnh đèn/phím.';
    alertBtn.hidden = true;
  } else {
    dot.classList.add('warn'); pill.classList.add('demo');
    ptxt.textContent = 'Chưa thấy M75 (Xem trước)'; sideLbl.textContent = 'Chưa kết nối M75';
  }

  if (st.permission_denied) {
    dot.className = 'status-dot warn';
    alert.className = 'alert-banner show';
    alertTxt.innerHTML = '<strong>Đã tìm thấy bàn phím M75</strong> nhưng Linux đang chặn quyền <code>/dev/hidraw</code>. Chạy lệnh sau 1 lần để mở quyền: <code>m75-studio --install-udev</code> (hoặc <code>curl -fsSL https://raw.githubusercontent.com/Reno-666/m75-studio/main/packaging/install-udev.sh | sudo bash</code>)';
    alertBtn.hidden = false;
    alertBtn.onclick = () => {
      navigator.clipboard?.writeText('m75-studio --install-udev');
      showToast('Đã sao chép lệnh cấp quyền udev');
    };
  }

  // Pin
  const bat = st.battery;
  const hasBat = typeof bat === 'number' && bat >= 0;
  document.getElementById('batPill').hidden = !hasBat;
  document.getElementById('batPillText').textContent = hasBat ? `${bat}%` : '--%';
  document.getElementById('sideBatText').textContent = hasBat ? `${bat}%` : '--%';
  const fill = document.getElementById('sideBatFill');
  fill.style.width = hasBat ? `${bat}%` : '0%';
  fill.classList.toggle('low', hasBat && bat <= 20);

  // LAN URL & QR
  if (st.lan_url) {
    document.getElementById('inpLanUrl').value = st.lan_url;
    document.getElementById('qrModalUrl').textContent = st.lan_url;
    const svg = renderQrSvg(st.lan_url);
    document.getElementById('qrBox').innerHTML = svg;
    document.getElementById('qrModalBox').innerHTML = svg;
  }
}

let sseSource = null;
function connectSSE() {
  if (sseSource) { sseSource.close(); sseSource = null; }
  if (hasAndroidDirect() && !state.bridgeBase) return;
  try {
    sseSource = new EventSource(apiUrl('/api/events'));
    sseSource.onmessage = (ev) => {
      try {
        const d = JSON.parse(ev.data);
        if (d.bands && d.bands.length === 19) {
          state.musicBands = d.bands;
          state.musicBeat = !!d.beat;
          for (let i = 0; i < 19; i++) {
            const bar = document.getElementById('specBar' + i);
            if (bar) bar.style.height = Math.max(6, d.bands[i]) + '%';
          }
        }
        if (d.audio_backend) document.getElementById('audioBackendPill').textContent = d.audio_backend;
        if (d.ambilight_avg) state.ambilightAvg = d.ambilight_avg;
        if (d.active_window !== undefined) document.getElementById('statActiveWin').textContent = d.active_window || '—';
        if (d.matched_rule !== undefined) document.getElementById('statRuleMatch').textContent = d.matched_rule ? `Đang áp dụng: ${d.matched_rule}` : 'Auto-Profile: Sẵn sàng';
        if (Array.isArray(d.fx_keys)) {
          const map = {};
          for (const item of d.fx_keys) map[item[0]] = [item[1], item[2], item[3]];
          state.fxLiveKeys = map;
        }
        if (d.mode && d.mode !== state.status.mode) pollStatus();
      } catch {}
    };
  } catch {}
}

// Callback để Android APK đẩy telemetry phổ nhạc Mic hoặc trạng thái USB/BT real-time vào WebView
window.__m75AndroidEvent = (jsonStr) => {
  try {
    const d = JSON.parse(jsonStr);
    if (d.status) updateDeviceStatus(d.status);
    if (d.bands && d.bands.length === 19) {
      state.musicBands = d.bands;
      state.musicBeat = !!d.beat;
      for (let i = 0; i < 19; i++) {
        const bar = document.getElementById('specBar' + i);
        if (bar) bar.style.height = Math.max(6, d.bands[i]) + '%';
      }
    }
  } catch {}
};

async function pollStatus() {
  const st = await apiGet('/api/status');
  if (st) updateDeviceStatus(st);
}

function serializeState() {
  return {
    light: state.light,
    sideLight: state.sideLight,
    fx: { ...state.fx, enabled: false },
    perKey: state.perKey,
    music: { ...state.music, enabled: false },
    keymapTop: state.keymapTop,
    keymapFn: state.keymapFn,
    macros: state.macros,
    system: state.system,
    pro: state.pro,
  };
}

function applyLoadedState(s) {
  if (!s || typeof s !== 'object') return;
  if (s.light) Object.assign(state.light, s.light);
  if (typeof s.sideLight === 'number') state.sideLight = s.sideLight;
  if (s.fx) Object.assign(state.fx, s.fx, { enabled: false });
  if (s.perKey) state.perKey = s.perKey;
  if (s.music) Object.assign(state.music, s.music, { enabled: false });
  if (s.keymapTop) state.keymapTop = s.keymapTop;
  if (s.keymapFn) state.keymapFn = s.keymapFn;
  if (Array.isArray(s.macros) && s.macros.length) state.macros = s.macros;
  if (s.system) Object.assign(state.system, s.system);
  if (s.pro) Object.assign(state.pro, s.pro);
  syncLightUI();
  renderMacros();
  renderAppRules();
  refreshRemapDots();
  document.getElementById('chkNoWin').checked = !!state.system.disable_win;
  document.getElementById('chkNoAltF4').checked = !!state.system.disable_alt_f4;
  document.getElementById('chkNoAltTab').checked = !!state.system.disable_alt_tab;
  document.getElementById('chkFnToggle').checked = !!state.system.fn_toggle;
  document.getElementById('selSleep').value = String(state.system.sleep_time ?? 2);
  document.getElementById('selDebounce').value = String(state.system.debounce_level ?? 1);
  document.getElementById('chkBatGuard').checked = !!state.pro.battery_guard_enabled;
  document.getElementById('rngBatThresh').value = String(state.pro.battery_guard_threshold ?? 20);
  document.getElementById('valBatThresh').textContent = (state.pro.battery_guard_threshold ?? 20) + '%';
  document.getElementById('chkAutoProfile').checked = !!state.pro.auto_profile_enabled;
}

function saveStateToDisk() {
  const payload = serializeState();
  localStorage.setItem('m75_state_v1', JSON.stringify(payload));
  apiPost('/api/state/save', payload);
}

// ==================== 10. TIỆN ÍCH & TRÌNH TẠO QR CODE OFFLINE (ISO 18004) ====================
function showToast(msg, isErr = false) {
  const t = document.getElementById('toast');
  t.textContent = msg;
  t.className = 'toast show' + (isErr ? ' err' : '');
  clearTimeout(showToast._tm);
  showToast._tm = setTimeout(() => { t.classList.remove('show'); }, 2800);
}

function escHtml(s) {
  return String(s).replace(/[&<>"']/g, c => ({ '&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;' }[c]));
}
function hexToRgb(h) {
  const n = parseInt(h.replace('#', ''), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}
function rgbToHex(r, g, b) {
  return '#' + [r, g, b].map(x => Math.max(0, Math.min(255, x | 0)).toString(16).padStart(2, '0')).join('');
}
function lerpRGB(a, b, t) {
  return [Math.round(a[0] + (b[0] - a[0]) * t), Math.round(a[1] + (b[1] - a[1]) * t), Math.round(a[2] + (b[2] - a[2]) * t)];
}
function scaleRGB(a, f) {
  const c = Math.max(0, Math.min(1, f));
  return [Math.round(a[0] * c), Math.round(a[1] * c), Math.round(a[2] * c)];
}
function hsvToRgb(h, s, v) {
  const c = v * s, x = c * (1 - Math.abs(((h / 60) % 2) - 1)), m = v - c;
  let r = 0, g = 0, b = 0;
  if (h < 60) [r, g, b] = [c, x, 0];
  else if (h < 120) [r, g, b] = [x, c, 0];
  else if (h < 180) [r, g, b] = [0, c, x];
  else if (h < 240) [r, g, b] = [0, x, c];
  else if (h < 300) [r, g, b] = [x, 0, c];
  else [r, g, b] = [c, 0, x];
  return [Math.round((r + m) * 255), Math.round((g + m) * 255), Math.round((b + m) * 255)];
}

// Bộ sinh QR Code chuẩn Version 2 (25x25, <=32 bytes) & Version 3 (29x29, <=53 bytes) Level L, Mask 0
function renderQrSvg(text) {
  const bytes = Array.from(new TextEncoder().encode(text));
  const ver = bytes.length <= 32 ? 2 : 3;
  const size = ver === 2 ? 25 : 29;
  const dataCap = ver === 2 ? 34 : 55;
  const ecLen = ver === 2 ? 10 : 15;
  if (bytes.length > dataCap - 2) return `<div style="color:#0F0F23;font-size:11px;word-break:break-all;padding:6px;">${escHtml(text)}</div>`;

  // 1. Mã hóa Byte Mode (0100) + len (8b) + payload + terminator + pad bytes
  const bits = [];
  const pushBits = (val, len) => { for (let i = len - 1; i >= 0; i--) bits.push((val >> i) & 1); };
  pushBits(0b0100, 4);
  pushBits(bytes.length, 8);
  bytes.forEach(b => pushBits(b, 8));
  for (let i = 0; i < 4 && bits.length < dataCap * 8; i++) bits.push(0);
  while (bits.length % 8 !== 0) bits.push(0);
  const cw = [];
  for (let i = 0; i < bits.length; i += 8) {
    let v = 0; for (let j = 0; j < 8; j++) v = (v << 1) | bits[i + j]; cw.push(v);
  }
  let padToggle = true;
  while (cw.length < dataCap) { cw.push(padToggle ? 0xEC : 0x11); padToggle = !padToggle; }

  // 2. Reed-Solomon GF(256) (poly 0x11D)
  const gfExp = new Uint8Array(512), gfLog = new Uint8Array(256);
  let x = 1;
  for (let i = 0; i < 255; i++) { gfExp[i] = x; gfLog[x] = i; x <<= 1; if (x & 256) x ^= 0x11D; }
  for (let i = 255; i < 512; i++) gfExp[i] = gfExp[i - 255];
  const gfMul = (a, b) => (a && b) ? gfExp[gfLog[a] + gfLog[b]] : 0;
  let gen = [1];
  for (let i = 0; i < ecLen; i++) {
    const next = new Array(gen.length + 1).fill(0);
    for (let j = 0; j < gen.length; j++) {
      next[j] ^= gen[j];
      next[j + 1] ^= gfMul(gen[j], gfExp[i]);
    }
    gen = next;
  }
  const rem = new Array(ecLen).fill(0);
  for (const b of cw) {
    const factor = b ^ rem.shift();
    rem.push(0);
    for (let j = 0; j < ecLen; j++) rem[j] ^= gfMul(gen[j + 1], factor);
  }
  const allCw = cw.concat(rem);

  // 3. Dựng ma trận QR
  const mod = Array.from({ length: size }, () => new Int8Array(size).fill(-1));
  const isFunc = Array.from({ length: size }, () => new Uint8Array(size));
  const setFunc = (r, c, v) => { if (r >= 0 && r < size && c >= 0 && c < size) { mod[r][c] = v ? 1 : 0; isFunc[r][c] = 1; } };
  const finder = (r0, c0) => {
    for (let r = -1; r <= 7; r++) for (let c = -1; c <= 7; c++) {
      const dark = (r >= 0 && r <= 6 && c >= 0 && c <= 6) && (r === 0 || r === 6 || c === 0 || c === 6 || (r >= 2 && r <= 4 && c >= 2 && c <= 4));
      setFunc(r0 + r, c0 + c, dark);
    }
  };
  finder(0, 0); finder(0, size - 7); finder(size - 7, 0);
  const alignPos = ver === 2 ? 18 : 22;
  for (let r = -2; r <= 2; r++) for (let c = -2; c <= 2; c++) {
    setFunc(alignPos + r, alignPos + c, Math.max(Math.abs(r), Math.abs(c)) !== 1);
  }
  for (let i = 8; i < size - 8; i++) { setFunc(6, i, i % 2 === 0); setFunc(i, 6, i % 2 === 0); }
  setFunc(size - 8, 8, true);

  // Format info: Level L (01), Mask 0 (000) -> 15-bit BCH = 0x77C4
  const fmt = 0x77C4;
  for (let i = 0; i <= 5; i++) setFunc(8, i, (fmt >> (14 - i)) & 1);
  setFunc(8, 7, (fmt >> 8) & 1); setFunc(8, 8, (fmt >> 7) & 1); setFunc(7, 8, (fmt >> 6) & 1);
  for (let i = 0; i <= 5; i++) setFunc(5 - i, 8, (fmt >> (5 - i)) & 1);
  for (let i = 0; i < 8; i++) setFunc(8, size - 1 - i, (fmt >> i) & 1);
  for (let i = 0; i < 7; i++) setFunc(size - 7 + i, 8, (fmt >> (14 - i)) & 1);

  // Ghi dữ liệu zigzag + Mask 0 ((r + c) % 2 === 0)
  let bitIdx = 0;
  let up = true;
  for (let col = size - 1; col >= 1; col -= 2) {
    if (col === 6) col--;
    for (let step = 0; step < size; step++) {
      const r = up ? size - 1 - step : step;
      for (let dc = 0; dc < 2; dc++) {
        const c = col - dc;
        if (!isFunc[r][c]) {
          const b = bitIdx < allCw.length * 8 ? ((allCw[bitIdx >> 3] >> (7 - (bitIdx & 7))) & 1) : 0;
          bitIdx++;
          mod[r][c] = ((r + c) % 2 === 0) ? (b ^ 1) : b;
        }
      }
    }
    up = !up;
  }

  let rects = '';
  for (let r = 0; r < size; r++) for (let c = 0; c < size; c++) {
    if (mod[r][c] === 1) rects += `<rect x="${c + 2}" y="${r + 2}" width="1" height="1"/>`;
  }
  const vb = size + 4;
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${vb} ${vb}" width="100%" height="100%" shape-rendering="crispEdges"><rect width="${vb}" height="${vb}" fill="#fff"/><g fill="#0F0F23">${rects}</g></svg>`;
}

// ==================== 11. KHỞI CHẠY ====================
async function boot() {
  buildKeyboard();
  buildControls();
  bindEvents();
  syncLightUI();
  syncStageViewBtns();
  renderMacros();
  renderAppRules();
  selectKey(39);

  // Tải state đã lưu từ server hoặc localStorage
  const remoteState = await apiGet('/api/state');
  if (remoteState && Object.keys(remoteState).length) applyLoadedState(remoteState);
  else {
    try { applyLoadedState(JSON.parse(localStorage.getItem('m75_state_v1') || '{}')); } catch {}
  }

  await pollStatus();
  connectSSE();
  setInterval(pollStatus, 8000);
  requestAnimationFrame(ledTick);
}

boot();

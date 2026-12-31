
// Taiwan visitor catalogue. Creator: HHHuang. License: MIT.
// SECURITY-FIRST: no passport/payment/personal data collection, no booking,
// no payment processing, no translation upload. Official/operator sites and
// emergency numbers are authoritative; no match = cannot_judge.
use serde::Serialize;
#[derive(Clone,Serialize)]
pub struct Entry{pub id:&'static str,pub category:&'static str,pub title_zh:&'static str,pub title_en:&'static str,pub agency_zh:&'static str,pub keywords:&'static str,pub official_url:&'static str,pub auth_zh:&'static str,pub documents_zh:&'static[&'static str],pub steps_zh:&'static[&'static str],pub progress_zh:&'static str}
pub const ENTRIES:&[Entry]=&[
Entry{id:"tourism",category:"景點住宿 Explore",title_zh:"官方旅遊資訊與旅客服務中心",title_en:"Official tourism information",agency_zh:"交通部觀光署",keywords:"tourism attractions visitor center 景點 旅遊 旅客服務中心 hotline 0800",official_url:"https://eng.taiwan.net.tw",auth_zh:"24小時旅遊諮詢 0800-011-765",documents_zh:&["護照影本自行保管，勿上傳不明網站"],steps_zh:&["查景點與旅客服務中心","確認開放時間與交通","需要協助撥0800-011-765"],progress_zh:"開放時間與活動以官方網站為準"},
Entry{id:"arrival",category:"入境通訊 Arrival",title_zh:"入境、簽證與停留資訊",title_en:"Entry, visa and stay information",agency_zh:"政府入口／移民相關機關",keywords:"visa entry arrival passport immigration 簽證 入境 護照 停留 arrival card",official_url:"https://www.taiwan.gov.tw/content_12.php",auth_zh:"入境資格依國籍與官方公告",documents_zh:&["護照","回程或續程證明（依規定）","住宿資訊"],steps_zh:&["出發前查官方入境規定","確認簽證或免簽天數","保存官方公告截圖離線備用"],progress_zh:"資格與天數以官方公告為準，查無不代表免簽"},
Entry{id:"sim-wifi",category:"入境通訊 Arrival",title_zh:"SIM、eSIM 與免費 Wi-Fi",title_en:"SIM, eSIM and free Wi-Fi",agency_zh:"電信業者／官方旅遊資訊",keywords:"sim esim wifi internet data roaming 上網 電話卡 無線網路 itaiwan",official_url:"https://eng.taiwan.net.tw",auth_zh:"購買SIM通常需護照，僅在業者官方櫃檯辦理",documents_zh:&["護照","相容4G/5G手機"],steps_zh:&["機場或市區官方櫃檯比較方案","確認效期與流量","測試通話與數據"],progress_zh:"方案價格與覆蓋以業者官方為準"},
Entry{id:"thsrc",category:"交通 Transport",title_zh:"台灣高鐵訂票",title_en:"Taiwan High Speed Rail booking",agency_zh:"台灣高鐵",keywords:"thsrc high speed rail train kaohsiung taichung 高鐵 訂票",official_url:"https://en.thsrc.com.tw",auth_zh:"訂票依官網規定，勿用不明代購連結",documents_zh:&["護照號碼（僅輸入官方網站）","付款工具"],steps_zh:&["官方網站查班次","訂票付款","保存取票代碼"],progress_zh:"班次、票價、退改以高鐵官網為準"},
Entry{id:"tra",category:"交通 Transport",title_zh:"台鐵訂票與時刻表",title_en:"Taiwan Railway booking and timetable",agency_zh:"國營臺灣鐵路股份有限公司",keywords:"tra taiwan railway train east coast 台鐵 火車 訂票 時刻表",official_url:"https://railway.gov.tw",auth_zh:"訂票依官網規定",documents_zh:&["護照號碼（僅輸入官方網站）","付款工具"],steps_zh:&["官方網站查班次","熱門路線提早訂票","保存取票資訊"],progress_zh:"班次與誤點以台鐵官網為準"},
Entry{id:"metro-bus",category:"交通 Transport",title_zh:"捷運、公車與轉乘",title_en:"Metro, bus and transfers",agency_zh:"各城市捷運／公車業者",keywords:"metro mrt bus transfer taipei kaohsiung 捷運 公車 轉乘",official_url:"https://english.metro.taipei",auth_zh:"進出站刷卡或購票",documents_zh:&["悠遊卡或一卡通","少量現金備用"],steps_zh:&["確認路線與末班車","上下車依規定刷卡","尖峰預留轉乘時間"],progress_zh:"各城市路線與票價以業者官網為準"},
Entry{id:"tdx",category:"交通 Transport",title_zh:"公共運輸即時資料入口",title_en:"Public transport data portal",agency_zh:"交通部 TDX",keywords:"tdx bus rail bike parking realtime 公車 即時 交通資料",official_url:"https://tdx.transportdata.tw",auth_zh:"開發者資料服務，旅客時刻表以業者為準",documents_zh:&["無"],steps_zh:&["查資料服務說明","即時資訊再至業者確認"],progress_zh:"即時到站以業者系統為準，缺資料=cannot_judge"},
Entry{id:"taxi-bike",category:"交通 Transport",title_zh:"計程車與公共自行車",title_en:"Taxi and public bike",agency_zh:"地方政府／業者",keywords:"taxi youbike bike rental 計程車 自行車 租車",official_url:"https://eng.taiwan.net.tw",auth_zh:"租借依業者規定，確認保險與還車點",documents_zh:&["悠遊卡或付款工具","駕照（租車依規定）"],steps_zh:&["使用官方或知名叫車管道","上車確認跳表或預估價","騎乘配戴安全帽並遵守交通規則"],progress_zh:"費率與站點以業者官方為準"},
Entry{id:"phrasebook",category:"語言翻譯 Language",title_zh:"離線常用語（中英日韓）",title_en:"Offline phrasebook (zh/en/ja/ko)",agency_zh:"本平台內建",keywords:"phrase translation language chinese japanese korean 翻譯 常用語 中文 日文 韓文",official_url:"https://eng.taiwan.net.tw",auth_zh:"本機常用語，不上傳文字",documents_zh:&["無"],steps_zh:&["下方常用語搜尋","出示中文給對方看","緊急用語優先"],progress_zh:"機器或常用語翻譯可能有誤，重要事項請找真人協助"},
Entry{id:"hotline-lang",category:"語言翻譯 Language",title_zh:"多語旅遊與外國人諮詢專線",title_en:"Multilingual visitor hotlines",agency_zh:"觀光署／內政部",keywords:"hotline english japanese korean help 1990 0800 諮詢 翻譯協助",official_url:"https://eng.taiwan.net.tw",auth_zh:"旅遊0800-011-765；外國人生活諮詢1990",documents_zh:&["所在位置","問題重點"],steps_zh:&["先說明語言需求","說明地點與需求","記錄回覆與案件資訊"],progress_zh:"服務語言與時間以官方公告為準"},
Entry{id:"emergency",category:"緊急安全 Emergency",title_zh:"緊急電話 110／119／112",title_en:"Emergency numbers 110 / 119 / 112",agency_zh:"警政／消防",keywords:"emergency police ambulance fire 110 119 112 警察 救護車 火災 緊急",official_url:"https://www.gov.tw",auth_zh:"警察110、消防救護119、行動電話緊急112、海巡118",documents_zh:&["所在地址或地標","傷病情形"],steps_zh:&["保持冷靜說明地點","說明事件與人數","依指示等待救援"],progress_zh:"本平台不代報案；緊急請直接撥打電話"},
Entry{id:"lost-medical",category:"緊急安全 Emergency",title_zh:"遺失護照、就醫與保險",title_en:"Lost passport, medical care and insurance",agency_zh:"警察／醫療院所／駐台機構",keywords:"lost passport hospital doctor insurance pharmacy 護照遺失 醫院 看醫生 保險 藥局",official_url:"https://www.taiwan.gov.tw/content_12.php",auth_zh:"先報警取得證明，再聯絡所屬國駐台機構",documents_zh:&["護照影本","保險資料","報案證明"],steps_zh:&["110或鄰近派出所報案","聯絡駐台機構補辦","就醫攜帶護照與保險資料"],progress_zh:"補辦與醫療費用以官方及院所為準"},
Entry{id:"scam",category:"緊急安全 Emergency",title_zh:"防詐騙與消費糾紛",title_en:"Scam prevention and consumer disputes",agency_zh:"警政／消保單位",keywords:"scam fraud dispute refund 詐騙 消費糾紛 退款 165",official_url:"https://www.gov.tw",auth_zh:"疑似詐騙撥165反詐騙專線",documents_zh:&["交易紀錄","對話截圖","店家資訊"],steps_zh:&["停止匯款與提供驗證碼","撥165確認","必要時110報案"],progress_zh:"勿提供密碼、驗證碼或遠端控制手機"},
Entry{id:"easycard",category:"支付金錢 Payment",title_zh:"悠遊卡 EasyCard",title_en:"EasyCard stored-value card",agency_zh:"悠遊卡股份有限公司",keywords:"easycard transit card top up 悠遊卡 儲值 捷運 公車",official_url:"https://www.easycard.com.tw/en/",auth_zh:"超商與捷運站購買儲值",documents_zh:&["現金或付款工具"],steps_zh:&["購買並儲值","進出站刷卡","離台前確認餘額處理方式"],progress_zh:"適用範圍與退費以業者官網為準"},
Entry{id:"cash-card",category:"支付金錢 Payment",title_zh:"現金、信用卡與換匯",title_en:"Cash, cards and currency exchange",agency_zh:"銀行／商家",keywords:"cash credit card atm exchange currency money 現金 信用卡 換匯 提款",official_url:"https://eng.taiwan.net.tw",auth_zh:"換匯至銀行或機場官方櫃檯，勿私下換匯",documents_zh:&["護照（換匯依規定）","信用卡"],steps_zh:&["備少量新台幣現金","確認商家收卡情形","ATM確認手續費與匯率"],progress_zh:"匯率即時變動，本平台不假造即時匯率"},
Entry{id:"weather",category:"天氣警戒 Weather",title_zh:"天氣、颱風與地震資訊",title_en:"Weather, typhoon and earthquake information",agency_zh:"中央氣象署",keywords:"weather typhoon earthquake rain 天氣 颱風 地震 下雨 警戒",official_url:"https://cwa.gov.tw",auth_zh:"以氣象署發布為準",documents_zh:&["行程地點"],steps_zh:&["出發前查預報與警特報","颱風期間避免山區海邊","收到警報依指示避難"],progress_zh:"缺資料或未發布不代表安全（cannot_judge）"},
Entry{id:"food-stay",category:"景點住宿 Explore",title_zh:"住宿、夜市與飲食需求",title_en:"Stay, night markets and dietary needs",agency_zh:"觀光署／業者",keywords:"hotel accommodation night market food vegetarian halal 住宿 夜市 素食 清真",official_url:"https://eng.taiwan.net.tw",auth_zh:"訂房僅用官方或可信平台，確認取消政策",documents_zh:&["護照","訂房確認"],steps_zh:&["確認合法旅宿與地址","飲食需求先用常用語出示","保留收據"],progress_zh:"價格與供應以業者為準"},
Entry{id:"tax-refund",category:"支付金錢 Payment",title_zh:"購物退稅與離境提醒",title_en:"Tax refund and departure reminders",agency_zh:"財政部／機場服務",keywords:"tax refund shopping departure airport 退稅 購物 離境 機場",official_url:"https://www.gov.tw",auth_zh:"退稅資格與門檻依官方公告",documents_zh:&["護照","發票與退稅單","商品（依規定查驗）"],steps_zh:&["購物時確認退稅資格","保存單據","提早至機場辦理"],progress_zh:"門檻與流程以官方公告為準"},
];
pub fn score(e:&Entry,q:&str)->i32{
 let q=q.trim().to_lowercase(); if q.is_empty(){return 1}
 let hay=format!("{} {} {} {} {}",e.category,e.title_zh,e.title_en.to_lowercase(),e.agency_zh,e.keywords);
 let mut s=0;
 for tok in q.split_whitespace(){ if hay.contains(tok){s+=10} }
 if hay.contains(&q){s+=20}
 let chars:Vec<char>=q.chars().collect();
 for w in chars.windows(2){if w.iter().all(|c|*c as u32>127){let b:String=w.iter().collect(); if hay.contains(&b){s+=2}}}
 s
}
pub fn search(q:&str,cat:&str)->Vec<&'static Entry>{
 let mut v:Vec<_>=ENTRIES.iter().filter(|e|cat.is_empty()||e.category==cat||e.category.contains(cat)).map(|e|(score(e,q),e)).filter(|(s,_)|q.trim().is_empty()||*s>0).collect();
 v.sort_by(|a,b|b.0.cmp(&a.0)); v.into_iter().map(|(_,e)|e).collect()
}
pub fn similar(id:&str)->Vec<&'static Entry>{
 let Some(base)=ENTRIES.iter().find(|e|e.id==id)else{return vec![]};
 let mut v:Vec<_>=ENTRIES.iter().filter(|e|e.id!=id).map(|e|{
   let mut s=if e.category==base.category{20}else{0};
   let bc:Vec<char>=base.keywords.chars().collect(); for w in bc.windows(2){if w.iter().all(|c|*c as u32>127){let b:String=w.iter().collect(); if e.keywords.contains(&b){s+=1}}}
   (s,e)}).filter(|(s,_)|*s>0).collect();
 v.sort_by(|a,b|b.0.cmp(&a.0)); v.truncate(5); v.into_iter().map(|(_,e)|e).collect()
}
#[derive(Clone,Serialize)]
pub struct Phrase{pub id:&'static str,pub category:&'static str,pub zh:&'static str,pub en:&'static str,pub ja:&'static str,pub ko:&'static str}
pub const PHRASES:&[Phrase]=&[
Phrase{id:"hello",category:"greeting",zh:"你好",en:"Hello",ja:"こんにちは",ko:"안녕하세요"},
Phrase{id:"thanks",category:"greeting",zh:"謝謝",en:"Thank you",ja:"ありがとうございます",ko:"감사합니다"},
Phrase{id:"excuse",category:"greeting",zh:"不好意思，請問一下",en:"Excuse me",ja:"すみません",ko:"실례합니다"},
Phrase{id:"station",category:"transport",zh:"車站在哪裡？",en:"Where is the station?",ja:"駅はどこですか？",ko:"역은 어디에 있습니까?"},
Phrase{id:"help",category:"emergency",zh:"我需要幫助",en:"I need help",ja:"助けてください",ko:"도움이 필요합니다"},
Phrase{id:"police",category:"emergency",zh:"請幫我報警",en:"Please call the police",ja:"警察を呼んでください",ko:"경찰을 불러 주세요"},
Phrase{id:"doctor",category:"emergency",zh:"我需要看醫生",en:"I need a doctor",ja:"医者が必要です",ko:"의사가 필요합니다"},
Phrase{id:"lost",category:"emergency",zh:"我迷路了",en:"I am lost",ja:"道に迷いました",ko:"길을 잃었어요"},
Phrase{id:"allergy",category:"food",zh:"我有食物過敏",en:"I have a food allergy",ja:"食物アレルギーがあります",ko:"음식 알레르기가 있어요"},
Phrase{id:"price",category:"payment",zh:"多少錢？",en:"How much is it?",ja:"いくらですか？",ko:"얼마예요?"},
Phrase{id:"check",category:"payment",zh:"結帳，謝謝",en:"Check, please",ja:"お会計をお願いします",ko:"계산해 주세요"},
Phrase{id:"spicy",category:"food",zh:"不要辣",en:"No spicy, please",ja:"辛くしないでください",ko:"맵지 않게 해 주세요"},
Phrase{id:"vegetarian",category:"food",zh:"我吃素",en:"I am vegetarian",ja:"ベジタリアンです",ko:"채식주의자입니다"},
Phrase{id:"address",category:"transport",zh:"請寫下地址",en:"Please write the address",ja:"住所を書いてください",ko:"주소를 적어 주세요"},
];
pub fn search_phrases(q:&str)->Vec<&'static Phrase>{
 let q=q.trim().to_lowercase();
 PHRASES.iter().filter(|p|q.is_empty()||format!("{} {} {} {} {}",p.category,p.zh,p.en.to_lowercase(),p.ja,p.ko).contains(&q)).collect()
}
#[cfg(test)]mod tests{use super::*;
#[test]fn keyword_and_similar(){assert_eq!(search("high speed rail","")[0].id,"thsrc");assert!(!similar("thsrc").is_empty());assert_eq!(search("","緊急安全").len(),3)}
#[test]fn official_https_tw_only(){assert!(ENTRIES.iter().all(|e|e.official_url.starts_with("https://")&&(e.official_url.contains(".tw")||e.official_url.contains(".taipei"))))}
#[test]fn phrases_offline(){assert_eq!(search_phrases("police")[0].zh,"請幫我報警");assert!(PHRASES.len()>=14)}
}

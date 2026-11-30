use hmac::{Hmac, Mac};
use mongodb::{
    bson::{doc, oid::ObjectId},
    options::IndexOptions,
    Client, Collection, IndexModel,
};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::env;
use tokio::sync::OnceCell;

type HmacSha256 = Hmac<Sha256>;

static MONGO_CLIENT: OnceCell<Client> = OnceCell::const_new();

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SessionPayload {
    pub full_name: String,
    pub phone: String,
    pub school: String,
    #[serde(default)]
    pub mahalla: String,
    pub started_at_ms: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ParticipantResult {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub full_name: String,
    pub phone: String,
    pub school: String,
    #[serde(default)]
    pub mahalla: String,
    pub score: usize,
    pub correct_count: usize,
    pub time_ms: i64,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct PublicQuestion {
    pub id: usize,
    pub q_uz: &'static str,
    pub q_ru: &'static str,
    pub options_uz: [&'static str; 4],
    pub options_ru: [&'static str; 4],
}

pub struct InternalQuestion {
    pub id: usize,
    pub q_uz: &'static str,
    pub q_ru: &'static str,
    pub options_uz: [&'static str; 4],
    pub options_ru: [&'static str; 4],
    pub correct_index: usize,
}

pub const QUESTIONS: [InternalQuestion; 30] = [
    InternalQuestion {
        id: 1,
        q_uz: "O‘zbekiston Respublikasining Konstitutsiyasi qachon qabul qilingan?",
        q_ru: "Когда была принята Конституция Республики Узбекистан?",
        options_uz: ["1991-yil 31-avgust", "1992-yil 8-dekabr", "1993-yil 10-dekabr", "1991-yil 18-noyabr"],
        options_ru: ["31 августа 1991 года", "8 декабря 1992 года", "10 декабря 1993 года", "18 ноября 1991 года"],
        correct_index: 1,
    },
    InternalQuestion {
        id: 2,
        q_uz: "O‘zbekiston Respublikasi Konstitutsiyasi Oliy Kengashning nechanchi sessiyasida qabul qilingan?",
        q_ru: "На какой сессии Верховного Совета была принята Конституция Республики Узбекистан?",
        options_uz: ["X sessiyasida", "XI sessiyasida", "XII sessiyasida", "VII sessiyasida"],
        options_ru: ["На X сессии", "На XI сессии", "На XII сессии", "На VII сессии"],
        correct_index: 2,
    },
    InternalQuestion {
        id: 3,
        q_uz: "Yangilangan tahrirdagi O‘zbekiston Respublikasi Konstitutsiyasi umumxalq referendumida qachon qabul qilindi?",
        q_ru: "Когда Конституция Республики Узбекистан в обновлённой редакции была принята на всенародном референдуме?",
        options_uz: ["2022-yil 1-may", "2023-yil 30-aprel", "2023-yil 8-dekabr", "2024-yil 27-oktabr"],
        options_ru: ["1 мая 2022 года", "30 апреля 2023 года", "8 декабря 2023 года", "27 октября 2024 года"],
        correct_index: 1,
    },
    InternalQuestion {
        id: 4,
        q_uz: "Konstitutsiyaga muvofiq, O‘zbekiston davlat hokimiyatining birdan-bir manbai kimdir?",
        q_ru: "Согласно Конституции, кто является единственным источником государственной власти в Узбекистане?",
        options_uz: ["Prezident", "Oliy Majlis", "Xalq", "Vazirlar Mahkamasi"],
        options_ru: ["Президент", "Олий Мажлис", "Народ", "Кабинет Министров"],
        correct_index: 2,
    },
    InternalQuestion {
        id: 5,
        q_uz: "Yangilangan Konstitutsiyaning 1-moddasiga ko‘ra, O‘zbekiston qanday davlat deb e’lon qilingan?",
        q_ru: "Согласно статье 1 обновлённой Конституции, каким государством провозглашён Узбекистан?",
        options_uz: ["Suveren, demokratik, huquqiy, ijtimoiy va dunyoviy davlat", "Federativ parlament respublika", "Unitar monarxiya", "Konstitutsion federatsiya"],
        options_ru: ["Суверенным, демократическим, правовым, социальным и светским государством", "Федеративной парламентской республикой", "Унитарной монархией", "Конституционной федерацией"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 6,
        q_uz: "O‘zbekiston Respublikasining davlat tili qaysi til hisoblanadi?",
        q_ru: "Какой язык является государственным языком Республики Узбекистан?",
        options_uz: ["Rus tili", "O‘zbek tili", "Qoraqalpoq tili", "Ingliz tili"],
        options_ru: ["Русский язык", "Узбекский язык", "Каракалпакский язык", "Английский язык"],
        correct_index: 1,
    },
    InternalQuestion {
        id: 7,
        q_uz: "Konstitutsiyaga ko‘ra, O‘zbekiston Respublikasi tarkibida qaysi suveren respublika mavjud?",
        q_ru: "Какая суверенная республика входит в состав Республики Узбекистан согласно Конституции?",
        options_uz: ["Qoraqalpog‘iston Respublikasi", "Toshkent viloyati", "Farg‘ona vodiysi", "Xorazm viloyati"],
        options_ru: ["Республика Каракалпакстан", "Ташкентская область", "Ферганская долина", "Хорезмская область"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 8,
        q_uz: "O‘zbekiston Respublikasining poytaxti qaysi shahar?",
        q_ru: "Какой город является столицей Республики Узбекистан?",
        options_uz: ["Samarqand", "Toshkent", "Buxoro", "Xiva"],
        options_ru: ["Самарканд", "Ташкент", "Бухара", "Хива"],
        correct_index: 1,
    },
    InternalQuestion {
        id: 9,
        q_uz: "Konstitutsiyada davlat hokimiyati qaysi tamoyilga asoslanadi?",
        q_ru: "На каком принципе основана государственная власть в Конституции?",
        options_uz: ["Hokimiyatlarning bo‘linishi tamoyiliga", "Bir partiyalik tizim tamoyiliga", "Markazlashgan boshqaruvga", "Harbiy boshqaruvga"],
        options_ru: ["На принципе разделения властей", "На принципе однопартийной системы", "На централизованном управлении", "На военном управлении"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 10,
        q_uz: "Konstitutsiyaga binoan, qonun chiqaruvchi hokimiyatni kim amalga оширади?",
        q_ru: "Кто осуществляет законодательную власть согласно Конституции?",
        options_uz: ["Vazirlar Mahkamasi", "O‘zbekiston Respublikasi Oliy Majlisi", "Konstitutsiyaviy sud", "Bosh prokuratura"],
        options_ru: ["Кабинет Министров", "Олий Мажлис Республики Узбекистан", "Конституционный суд", "Генеральная прокуратура"],
        correct_index: 1,
    },
    InternalQuestion {
        id: 11,
        q_uz: "Ijro etuvchi hokimiyatni kim boshqaradi?",
        q_ru: "Кто возглавляет исполнительную власть?",
        options_uz: ["Oliy sud raisi", "O‘zbekiston Respublikasi Vazirlar Mahkamasi", "Senat raisi", "Markaziy saylov komissiyasi"],
        options_ru: ["Председатель Верховного суда", "Кабинет Министров Республики Узбекистан", "Председатель Сената", "Центральная избирательная комиссия"],
        correct_index: 1,
    },
    InternalQuestion {
        id: 12,
        q_uz: "O‘zbekiston Respublikasining Prezidenti ayni paytda kim hisoblanadi?",
        q_ru: "Кем одновременно является Президент Республики Узбекистан?",
        options_uz: ["Davlat boshlig‘i va ijro etuvchi hokimiyat rahbari", "Faqat parlament spikeri", "Faqat sud tizimi rahbari", "Mahalliy kengash rahbari"],
        options_ru: ["Главой государства и руководителем исполнительной власти", "Только спикером парламента", "Только руководителем судебной системы", "Главой местного совета"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 13,
        q_uz: "Konstitutsiyaga muvofiq, O‘zbekiston Respublikasi Prezidenti qancha muddatga saylanadi?",
        q_ru: "На какой срок избирается Президент Республики Узбекистан согласно Конституции?",
        options_uz: ["4 yilga", "5 yilga", "7 yilga", "6 yilga"],
        options_ru: ["На 4 года", "На 5 лет", "На 7 лет", "На 6 лет"],
        correct_index: 2,
    },
    InternalQuestion {
        id: 14,
        q_uz: "Sud hokimiyati qonun chiqaruvchi va ijro etuvchi hokimiyatlardan qanday faoliyat yuritadi?",
        q_ru: "Как действует судебная власть по отношению к законодательной и исполнительной властям?",
        options_uz: ["Ulardan mustaqil holda", "Vazirlar Mahkamasiga bo‘ysunib", "Faqat hokimiyat qarori bilan", "Saylov komissiyasiga bo‘ysunib"],
        options_ru: ["Независимо от них", "В подчинении Кабинету Министров", "Только по решению хокимията", "В подчинении избирательной комиссии"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 15,
        q_uz: "Konstitutsiyada inson huquq va erkinliklari qanday qadriyat sifatida belgilangan?",
        q_ru: "Какой ценностью определены права и свободы человека в Конституции?",
        options_uz: ["Oliy qadriyat sifatida", "Faqat vaqtinchalik imtiyoz sifatida", "Iqtisodiy ko‘rsatkich sifatida", "Ixtiyoriy tavsiya sifatida"],
        options_ru: ["Как высшая ценность", "Как временная привилегия", "Как экономический показатель", "Как добровольная рекомендация"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 16,
        q_uz: "Har kimning yashash huquqi qanday huquq hisoblanadi?",
        q_ru: "Каким правом является право каждого человека на жизнь?",
        options_uz: ["Ajralmas (tabiiy) huquq", "Faqat mehnat stajiga bog‘liq huquq", "Cheklanadigan imtiyoz", "Faqat shahar aholisiga xos huquq"],
        options_ru: ["Неотъемлемым правом", "Правом, зависящим только от стажа", "Ограничиваемой привилегией", "Правом только городских жителей"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 17,
        q_uz: "Konstitutsiyaga ko‘ra, O‘zbekistonda o‘lim jazosi qanday holatda qo‘llaniladi?",
        q_ru: "В каком случае в Узбекистане применяется смертная казнь согласно Конституции?",
        options_uz: ["Taqiqlangan", "Faqat favqulodda holatda", "Oliy sud qarori bilan", "Referendum asosida"],
        options_ru: ["Запрещена", "Только при чрезвычайном положении", "По решению Верховного суда", "На основании референдума"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 18,
        q_uz: "Har kimning o‘z sha’ni va obro‘sini himoya qilish, shaxsiy hayot daxlsizligi huquqi nimaga asoslanadi?",
        q_ru: "На чём основано право каждого на защиту чести и достоинства и неприкосновенность частной жизни?",
        options_uz: ["Konstitutsiya va qonun himoyasiga", "Faqat shaxsiy murojaatga", "Mahalla tavsiyasiga", "Kasaba uyushmasi qaroriga"],
        options_ru: ["На защите Конституции и закона", "Только на личном обращении", "На рекомендации махалли", "На решении профсоюза"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 19,
        q_uz: "Yangilangan Konstitutsiyaga muvofiq, umumiy o‘rta ta’lim qanday shaklda ta’minlanadi?",
        q_ru: "Согласно обновлённой Конституции, в какой форме обеспечивается общее среднее образование?",
        options_uz: ["Majburiy va bepul", "Faqat pullik kontrakt asosida", "Faqat masofaviy", "Ixtiyoriy pullik"],
        options_ru: ["Обязательное и бесплатное", "Только на платно-контрактной основе", "Только дистанционное", "Добровольное платное"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 20,
        q_uz: "Konstitutsiyaga ko‘ra, o‘qituvchining mehnati jamiyat va davlat tomonidan qanday e’tirof etiladi?",
        q_ru: "Как признаётся труд учителя обществом и государством согласно Конституции?",
        options_uz: ["Jamiyatni rivojlantirish va sog‘lom, barkamol avlodni shakllantirishning asosi sifatida", "Faqat xizmat ko‘rsatish sohasi sifatida", "Vaqtinchalik bandlik turi sifatida", "Mahalliy tashabbus sifatida"],
        options_ru: ["Как основа развития общества и формирования здорового, гармоничного поколения", "Только как сфера услуг", "Как вид временной занятости", "Как местная инициатива"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 21,
        q_uz: "Har kim malakali tibbiy yordam olishga haqlimi?",
        q_ru: "Имеет ли каждый право на получение квалифицированной медицинской помощи?",
        options_uz: ["Ha, qonunda belgilangan tartibda", "Faqat sug‘urta bo‘lganda", "Faqat kattalar uchun", "Faqat poytaxtda"],
        options_ru: ["Да, в порядке, установленном законом", "Только при наличии страховки", "Только для взрослых", "Только в столице"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 22,
        q_uz: "Fuqarolarning asosiy konstitutsiyaviy burchlaridan biri qaysi?",
        q_ru: "Какая из перечисленных является одной из основных конституционных обязанностей граждан?",
        options_uz: ["Konstitutsiya va qonunlarga rioya etish, boshqa shaxslarning huquqlarini hurmat qilish", "Soliqlarni ixtiyoriy vaqtda to‘lash", "Saylovlarda majburiy nomzod ko‘rsatish", "Faqat davlat korxonasida ishlash"],
        options_ru: ["Соблюдать Конституцию и законы, уважать права других лиц", "Платить налоги в произвольное время", "Обязательно выдвигать кандидатов на выборах", "Работать только на госпредприятии"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 23,
        q_uz: "Fuqarolar qonun bilan belgilangan soliqlarni va yig‘imlarni to‘lashga majburmi?",
        q_ru: "Обязаны ли граждане уплачивать налоги и сборы, установленные законом?",
        options_uz: ["Ha, bu konstitutsiyaviy burch", "Faqat tadbirkorlar majbur", "Faqat yil oxirida", "Faqat 30 yoshdan keyin"],
        options_ru: ["Да, это конституционная обязанность", "Обязаны только предприниматели", "Только в конце года", "Только после 30 лет"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 24,
        q_uz: "Xalq tarixiy, ma’naviy va madaniy merosini asrash kimga bog‘liq?",
        q_ru: "От кого зависит сохранение исторического, духовного и культурного наследия народа?",
        options_uz: ["Davlat va har bir fuqaro burchiga", "Faqat muzey xodimlariga", "Faqat arxeologlarga", "Faqat xorijiy tashkilotlarga"],
        options_ru: ["От государства и обязанности каждого гражданина", "Только от сотрудников музеев", "Только от археологов", "Только от зарубежных организаций"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 25,
        q_uz: "O‘zbekiston Respublikasi fuqarolarining davlat va jamiyat ishlarini boshqarishda ishtirok etish huquqi qanday amalga oshiriladi?",
        q_ru: "Как реализуется право граждан Узбекистана на участие в управлении делами государства и общества?",
        options_uz: ["Bevosita hamda o‘z vakillari orqali", "Faqat yozma ariza bilan", "Faqat sud orqali", "Faqat referendumsiz"],
        options_ru: ["Непосредственно и через своих представителей", "Только письменным заявлением", "Только через суд", "Только без референдума"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 26,
        q_uz: "Konstitutsiyaga ko‘ra, saylov huquqi necha yoshdan boshlab vujudga keladi?",
        q_ru: "С какого возраста возникает избирательное право согласно Конституции?",
        options_uz: ["16 yoshdan", "18 yoshdan", "21 yoshdan", "25 yoshdan"],
        options_ru: ["С 16 лет", "С 18 лет", "С 21 года", "С 25 лет"],
        correct_index: 1,
    },
    InternalQuestion {
        id: 27,
        q_uz: "O‘zbekiston Respublikasi Konstitutsiyasida nechta bo‘lim mavjud?",
        q_ru: "Сколько разделов содержится в Конституции Республики Узбекистан?",
        options_uz: ["4 ta bo‘lim", "6 ta bo‘lim", "8 ta bo‘lim", "10 ta bo‘lim"],
        options_ru: ["4 раздела", "6 разделов", "8 разделов", "10 разделов"],
        correct_index: 1,
    },
    InternalQuestion {
        id: 28,
        q_uz: "O‘zbekiston Respublikasi Konstitutsiyasida nechta modda mavjud (yangilangan tahrirda)?",
        q_ru: "Сколько статей содержится в Конституции Республики Узбекистан (в обновлённой редакции)?",
        options_uz: ["128 ta modda", "155 ta modda", "110 ta modda", "140 ta modda"],
        options_ru: ["128 статей", "155 статей", "110 статей", "140 статей"],
        correct_index: 1,
    },
    InternalQuestion {
        id: 29,
        q_uz: "Konstitutsiyaga muvofiq, mulk daxlsizligi qanday ta’minlanadi?",
        q_ru: "Как обеспечивается неприкосновенность собственности согласно Конституции?",
        options_uz: ["Davlat himoyasida bo‘lib, faqat qonunda nazarda tutilgan hollarda va tartibda cheklanishi mumkin", "Har qanday vaqtda hokim qarori bilan olib qo‘yilishi mumkin", "Faqat ko‘chmas mulkka tatbiq etiladi", "Faqat chet el fuqarolariga beriladi"],
        options_ru: ["Находится под защитой государства и может ограничиваться только в случаях и порядке, предусмотренных законом", "Может изыматься в любое время по решению хокима", "Распространяется только на недвижимость", "Предоставляется только иностранным гражданам"],
        correct_index: 0,
    },
    InternalQuestion {
        id: 30,
        q_uz: "8-dekabr — O‘zbekiston Respublikasi Konstitutsiyasi kuni qanday bayram hisoblanadi?",
        q_ru: "Каким праздником является 8 декабря — День Конституции Республики Узбекистан?",
        options_uz: ["Umumxalq bayrami (dam olish kuni)", "Faqat kasb bayrami", "Faqat talabalar kuni", "Ish kuni"],
        options_ru: ["Всенародным праздником (нерабочим днём)", "Только профессиональным праздником", "Только днём студентов", "Рабочим днём"],
        correct_index: 0,
    },
];

pub fn get_public_questions() -> Vec<PublicQuestion> {
    QUESTIONS
        .iter()
        .map(|q| PublicQuestion {
            id: q.id,
            q_uz: q.q_uz,
            q_ru: q.q_ru,
            options_uz: q.options_uz,
            options_ru: q.options_ru,
        })
        .collect()
}

pub async fn get_collection() -> Result<Collection<ParticipantResult>, mongodb::error::Error> {
    let client = MONGO_CLIENT
        .get_or_try_init(|| async {
            let uri = env::var("MONGODB_URI").expect("MONGODB_URI kiritilmagan!");
            Client::with_uri_str(&uri).await
        })
        .await?;

    let db = client.database("angren_flag_quiz");
    let coll = db.collection::<ParticipantResult>("results");

    let index = IndexModel::builder()
        .keys(doc! { "score": -1, "time_ms": 1 })
        .options(IndexOptions::builder().build())
        .build();
    let _ = coll.create_index(index).await;

    Ok(coll)
}

fn secret_key() -> String {
    env::var("QUIZ_SECRET_KEY").unwrap_or_else(|_| "angren_bayroq_2026_secret_key".to_string())
}

pub fn create_session_token(payload: &SessionPayload) -> String {
    let json = serde_json::to_string(payload).unwrap();
    let hex_data = hex::encode(json.as_bytes());
    let mut mac = HmacSha256::new_from_slice(secret_key().as_bytes()).unwrap();
    mac.update(hex_data.as_bytes());
    let sig = hex::encode(mac.finalize().into_bytes());
    format!("{}.{}", hex_data, sig)
}

pub fn verify_session_token(token: &str) -> Option<SessionPayload> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 2 {
        return None;
    }
    let mut mac = HmacSha256::new_from_slice(secret_key().as_bytes()).ok()?;
    mac.update(parts[0].as_bytes());
    let expected_sig = hex::encode(mac.finalize().into_bytes());
    if expected_sig != parts[1] {
        return None;
    }
    let bytes = hex::decode(parts[0]).ok()?;
    serde_json::from_slice(&bytes).ok()
}

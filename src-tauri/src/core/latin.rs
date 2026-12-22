//! Which language is this text in Latin letters? Small word lists and letters
//! only one language uses; no model, no network, a few microseconds.
//!
//! It decides three things only: whether a message is already in the user's own
//! language (then nothing is translated), the badge, and which language a reply
//! goes to. The translation itself always lets the provider detect the source.
//! An unsure text is therefore "unknown", never a guess.

use super::lang::Lang;
use ime_core::telex::is_syllable;

/// Common short words, chat first. A word may be in several lists.
const WORDS: &[(Lang, &str)] = &[
    (Lang::En, "the a an is are was were am i you he she it we they my your his her our their me him us them this that these those \
        do does did don't not no yes what who where when why how which and or but if so because of to in on at for with from by about \
        have has had can could will would should must be been going go come get got need want know think see look let's let i'm \
        it's you're he's there here now then just like good nice please thanks thank sorry hello hi hey ok team help all any some \
        more very much out up down back one time wait buy sell trade really never always still"),
    (Lang::Es, "el la los las un una unos unas de del al y o pero que qué quien quién donde dónde cuando cuándo como cómo por porque \
        para con sin en es son era está están estoy estás estamos soy eres somos hay ser estar no sí si yo tú él ella nosotros ellos \
        me te se nos lo le les mi tu su mis tus sus este esta esto ese esa eso muy más menos bien mal bueno buena hola gracias favor \
        vamos vamonos voy va vas tengo tiene tienes tenemos estaba necesitamos antes desde quiero quiere quieres puedo puede puedes necesito hacer ahora aquí allí hoy mañana \
        todo todos nada nadie algo también ya aún ayuda equipo amigo amigos alguien juego jugar espera ven cuánto fue ha he han mucho"),
    (Lang::Pt, "o a os as um uma uns umas de do da dos das no na nos nas ao à e ou mas que quem onde quando como por porque para pra com \
        sem em é são era está estão estou estamos sou somos ser estar não sim eu você vocês ele ela nós eles elas me te se lhe meu minha \
        seu sua teu tua isso isto este esta esse essa aquele muito mais menos bem mal bom boa oi olá obrigado obrigada favor vamos vou vai \
        tenho tem quero quer posso pode gosto antes preciso fazer agora aqui ali hoje amanhã tudo todos nada ninguém alguém também já ainda ajuda \
        time amigo jogo jogar espera vem foi há até gente cara né tá tô"),
    (Lang::Fr, "le la les l un une des du de d au aux et ou mais que qu quoi qui où quand comment pourquoi parce pour avec sans dans en sur \
        est sont était suis es êtes sommes être c ce cet cette ces ça j je tu t il elle on nous vous ils elles me m te se s mon ma mes ton \
        ta tes son sa ses notre votre leur ne n pas non oui plus moins très bien mal bon bonne bonjour salut merci plaît y a ai as avons \
        avez ont vais va vas allons allez veux veut peux peut faut besoin faire fait maintenant ici là aujourd hui demain tout tous rien \
        quelqu personne aussi déjà encore aide équipe jouer attends viens si été à"),
    (Lang::De, "der die das den dem des ein eine einen einem einer und oder aber dass was wer wo wann wie warum weil für mit ohne in im an \
        am auf aus bei von zu zum zur nach ist sind war bin bist seid sein ich du er sie es wir ihr mich mir dich dir ihn ihm uns euch mein \
        meine dein deine nicht kein keine nein ja sehr mehr gut hallo danke bitte habe hast hat haben kann kannst können will willst wollen \
        muss brauche brauchen machen gehen geht komm kommt jetzt immer hier dort heute morgen alles alle nichts jemand auch schon noch hilfe team \
        spielen warte warten wird werden man nur sich"),
    (Lang::It, "il lo la i gli le l un uno una di del della dei delle da dal al alla e ed o ma che chi dove quando come perché per con senza in \
        nel nella su è sono era sei siamo siete essere io tu lui lei noi voi loro mi ti si ci vi mio mia tuo tua suo sua questo questa quello \
        quella non no sì molto più meno bene male buono buona ciao grazie favore andiamo vado va vai ho hai ha abbiamo hanno voglio vuole vuoi \
        posso può puoi potete avete vanno sta stai stiamo egli amo ogni vero devo fare adesso ora qui qua lì oggi domani tutto tutti niente nessuno qualcuno anche già ancora aiuto squadra \
        giocare aspetta vieni cosa c stato"),
    (Lang::Tr, "bir bu şu o ve veya ama ki ne kim nerede nereye neden niye nasıl için ile gibi mi mı mu mü var yok değil evet hayır ben sen \
        biz siz onlar bana sana beni seni onu ona benim senin bizim çok daha az iyi kötü güzel merhaba selam teşekkürler teşekkür sağol \
        lütfen tamam gel gelin git gidelim hadi haydi istiyorum istiyor lazım olur olsun yardım şimdi burada orada bugün yarın her şey \
        hepsi hiç kimse biri de da takım oyun bekle kaç abi arkadaşlar bunu tom'un oldu etti"),
    (Lang::Id, "yang ini itu dan atau tapi tetapi apa siapa mana dimana kapan kenapa mengapa bagaimana gimana karena untuk dengan tanpa dari ke \
        pada adalah ada tidak tak nggak gak ga bukan ya iya saya aku kamu kau anda dia kita kami mereka nya sangat terlalu mungkin lebih baik bagus halo hai \
        terima kasih makasih tolong ayo mau ingin bisa boleh harus perlu butuh pergi datang sini sana sekarang nanti hari besok semua \
        sesuatu seseorang juga sudah udah belum masih lagi bantu bantuan tim main tunggu dong sih kok deh jangan akan telah orang banyak jual beli"),
    (Lang::Vi, "là và có không cho với tôi mình anh em chị ông bà cô chú bé nó chúng ta mày tao cậu gì sao nào thì mà nhé nha nhá \
        này kia nhà cái con hãy đi à á ừ ơi chào xin ai quá lên ra vào khi nên còn cũng đã sẽ đang bị của"),
];

/// Letters that point at one language (or, listed twice, at two of them).
const LETTERS: &[(Lang, &str)] = &[
    (Lang::Es, "ñ¿¡"),
    (Lang::De, "ßäöü"),
    (Lang::Tr, "ğışçöü"),
    (Lang::Fr, "œëïûîçèùêâ"),
    (Lang::Pt, "ãõçêâ"),
    (Lang::It, "èùìò"),
];

/// Letters with a mark that only Vietnamese uses: ă ơ ư đ, hooks, dots below,
/// a second mark on top of â ê ô, and tildes other languages do not have.
const VI_ONLY: &str = "ảạăằắẳẵặầấẩẫậẻẽẹềếểễệỉĩịỏọồốổỗộơờớởỡợủũụưừứửữựỳỷỹỵđ";

pub fn has_vi_only_letter(text: &str) -> bool {
    text.chars().flat_map(char::to_lowercase).any(|c| VI_ONLY.contains(c))
}

fn words(text: &str) -> Vec<String> {
    text.replace('’', "'")
        .to_lowercase()
        // Lowercasing the Turkish capital İ leaves a combining dot behind.
        .replace('\u{307}', "")
        .split(|c: char| !(c.is_alphabetic() || c == '\''))
        .map(|w| w.trim_matches('\'').to_string())
        .filter(|w| !w.is_empty())
        .collect()
}

/// Points of the best language and of the runner-up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Guess {
    pub lang: Lang,
    pub points: usize,
    pub second: usize,
}

/// The language `text` most looks like; `None` without any evidence.
/// `points == second` means the evidence does not decide.
pub fn guess(text: &str) -> Option<Guess> {
    let words = words(text);
    let lower: String = text.to_lowercase();
    let mut best: Option<Guess> = None;
    for (lang, list) in WORDS {
        let known = |w: &str| list.split_whitespace().any(|x| x == w);
        let mut points = 0;
        for w in &words {
            // "wouldn't": only English; its "t" alone is also a French word.
            let negated = w.ends_with("n't");
            if known(w) || (negated && *lang == Lang::En) {
                points += 2;
            } else if w.contains('\'') && !negated {
                // "j'ai", "l'ho", "c'est": the parts are the words.
                points += w.split('\'').filter(|p| known(p)).count();
            }
            // Accents French or Spanish also have (à, é, ô...) in a word shaped
            // like one Vietnamese syllable: weak evidence for Vietnamese.
            if *lang == Lang::Vi && !w.is_ascii() && is_syllable(w) {
                points += 1;
            }
        }
        if let Some((_, letters)) = LETTERS.iter().find(|(l, _)| l == lang) {
            points += lower.chars().filter(|c| letters.contains(*c)).count().min(3);
        }
        match &mut best {
            Some(b) if points > b.points => *b = Guess { lang: *lang, points, second: b.points },
            Some(b) => b.second = b.second.max(points),
            None => best = Some(Guess { lang: *lang, points, second: 0 }),
        }
    }
    best.filter(|b| b.points > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn top(text: &str) -> Option<Lang> {
        guess(text).filter(|g| g.points > g.second).map(|g| g.lang)
    }

    #[test]
    fn chat_in_each_language() {
        for (text, want) in [
            ("¿dónde estás? necesito ayuda", Lang::Es),
            ("vamos todos al norte", Lang::Es),
            ("onde você está? preciso de ajuda", Lang::Pt),
            ("não tenho poção", Lang::Pt),
            ("où es-tu ? j'ai besoin d'aide", Lang::Fr),
            ("on va à la base", Lang::Fr),
            ("wo bist du? ich brauche Hilfe", Lang::De),
            ("dove sei? ho bisogno di aiuto", Lang::It),
            ("neredesin? yardım lazım", Lang::Tr),
            ("kamu dimana? tolong bantu saya", Lang::Id),
            ("where are you? i need help", Lang::En),
            ("tom wouldn't stop", Lang::En),
            ("tôi là ai", Lang::Vi),
            ("có ai không", Lang::Vi),
            ("mình không có tiền", Lang::Vi),
        ] {
            assert_eq!(top(text), Some(want), "{text}: {:?}", guess(text));
        }
    }

    #[test]
    fn no_evidence_is_no_guess() {
        assert_eq!(guess("mid 123"), None);
        assert_eq!(guess(""), None);
    }

    #[test]
    fn vietnamese_only_letters() {
        assert!(has_vi_only_letter("đi"));
        assert!(has_vi_only_letter("CHỢ"));
        assert!(!has_vi_only_letter("où est-il déjà allé, señor? não"));
    }
}

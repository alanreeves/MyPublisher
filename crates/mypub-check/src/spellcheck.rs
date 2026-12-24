use mypub_model::{ObjectId, Publication, StoryId};
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct SpellingError {
    pub story_id: StoryId,
    pub object_id: Option<ObjectId>,
    pub word: String,
    pub suggestions: Vec<String>,
}

/// Pure-Rust offline English + Desktop Publishing spell checker.
pub struct SpellChecker {
    dict: HashSet<String>,
}

impl Default for SpellChecker {
    fn default() -> Self {
        Self::new()
    }
}

impl SpellChecker {
    pub fn new() -> Self {
        let mut dict = HashSet::new();
        for w in CORE_WORDS.split_whitespace() {
            dict.insert(w.to_lowercase());
        }
        Self { dict }
    }

    pub fn add_word(&mut self, word: &str) {
        self.dict.insert(word.trim().to_lowercase());
    }

    pub fn is_correct(&self, word: &str) -> bool {
        let clean: String = word.chars().filter(|c| c.is_alphabetic() || *c == '\'').collect();
        if clean.len() <= 2 || clean.chars().all(|c| c.is_uppercase()) {
            return true;
        }
        let lower = clean.to_lowercase();
        if self.dict.contains(&lower) {
            return true;
        }
        // Basic morphological suffix stripping (plurals, -ed, -ing, -ly)
        for suffix in ["s", "es", "ed", "ing", "ly", "er", "est", "'s"] {
            if let Some(stem) = lower.strip_suffix(suffix) {
                if stem.len() >= 3 && (self.dict.contains(stem) || self.dict.contains(&format!("{stem}e"))) {
                    return true;
                }
            }
        }
        false
    }

    pub fn suggest(&self, word: &str, max_results: usize) -> Vec<String> {
        let lower = word.to_lowercase();
        let mut scored: Vec<(usize, &String)> = self
            .dict
            .iter()
            .filter(|cand| (cand.len() as isize - lower.len() as isize).abs() <= 2)
            .map(|cand| (levenshtein(&lower, cand), cand))
            .filter(|(d, _)| *d <= 2)
            .collect();
        scored.sort_by_key(|(d, s)| (*d, s.len()));
        scored.into_iter().take(max_results).map(|(_, s)| s.clone()).collect()
    }

    pub fn check_publication(&self, doc: &Publication) -> Vec<SpellingError> {
        let mut errors = Vec::new();
        for (&_sid, story) in &doc.stories {
            let oid = story.linked_frames.first().copied();
            let text = story.plain_text();
            for raw in text.split_whitespace() {
                if raw.contains('«') || raw.contains('»') || raw.contains('@') || raw.contains("www.") {
                    continue;
                }
                let clean: String = raw.chars().filter(|c| c.is_alphabetic()).collect();
                if clean.len() > 2 && !self.is_correct(&clean) {
                    errors.push(SpellingError {
                        story_id: story.id,
                        object_id: oid,
                        suggestions: self.suggest(&clean, 4),
                        word: clean,
                    });
                }
            }
        }
        errors
    }
}

fn levenshtein(a: &str, b: &str) -> usize {
    let av: Vec<char> = a.chars().collect();
    let bv: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=bv.len()).collect();
    let mut curr = vec![0; bv.len() + 1];
    for (i, &ac) in av.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &bc) in bv.iter().enumerate() {
            let cost = usize::from(ac != bc);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[bv.len()]
}

const CORE_WORDS: &str = "
a about above across add address admission afternoon after again all allow almost along also always
am among amount an and annual another any anyone anything apply april are area around arrange article
artisan as ask at attention auditorium august automatically award awarded back background balance balanced
banner bar based baseline be because become been before begin behind being below benefit best better between
bistro black blank bleed block blocks blue board bold book booklet bookmark border borders both bottom box
boxes brand brochure build building bullet business but by calendar callout can card cards catalog celebrate
center certificate change chapter character characters check checker choose christmas circle city classic
clear click clip close club color colors column columns come commercial community company complete compress
contact contain content continue continued control copy corner could coupon course courses cover craft
crafting create created creative crop crisp custom customer cut dark data date dates day days deadline
dear december dedication default delete deliver delivers demo demos design designed designer desktop detail
detailed details dialog different dimension dimensions direct direction directory discount display distribute
do document does done door double down drag draw drawing drop due each early edit edition editorial effect
effects eight either element email embed embedded empty enable end enjoy enough enter entry error event
events every everyone example excellence exclusive export express extend extra eye face facing fall family
fast feature featured features february feel few field fields file files fill find fine finish first fit
five flip flow flowing flyer fold folded font fonts footer for format formatting forward four frame frames
free freely friday from front full gallery gazette general generate get gift give go gold good graphic
graphics great greeting grid group grow guide guides had half hand handle happy harbor has have he header
headers heading headline height hello help her here highlight highlights high him his history home horizontal
house how idea ideas if illustration image images impact import in include included index info information
insert inside inspiration install instant into invitation invoice is issue it item itemized its january join
joy july june just keep key kind know label landscape language large last layout lead learn learning left
legal letter level library light line lines link linked list listing live local location lock logo long look
looking low made mail mailing mailings main make making manage manager manual many march margin margins
mark marks master masthead may me menu merge merged message method middle might mini minimum minute mirror
missing mode model modern monday month monthly more most move much multi multiple must my mypublisher name
names navigation near need net network networking never new news newsletter next nine no none normal northwind
not note notes nothing november now number numbers object objects october of off offer office offline often
old on once one online only open option options or order organization orientation original other our out
outline output outside over overflow overlap own pack page pages panel paper paragraph paragraphs part parts
pass paste pattern pdf people per percent personalize phone photo photograph picture pictures place placeholder
plain plan please plus point points portrait position possible poster power press preview price prices primary
print printer printing prizes product professional program project projects promotional proof proofing proud
proudly publish publisher publishing pull purchase quality quarter quick quote radial range rate ratio read
reader readers ready real rebrand recent recipient recipients recognition red redo reference reflow refresh
refreshments registration regular remove rename repeat repeating replace report resolution resize result
results return review ribbon rich right rotate rotation round row rows rule ruler run rust safe sale salmon
same sample save scale schedule scheme schemes scratch screen seal search season seasonal second section see
select selected selection send september set sets setting settings seven shadow shape shapes share sheet
sheets shift shipping short show showcase shrink side sidebar signature simple single six size sizes small
smart smooth snap solid some something soup source space spacing span special spell spelling spread square
stamp standard star starburst start starters state status step steps still stop story stories straight stretch
strike stroke strong studio style styles sub subject subtitle summer sun sunday support sure swap symbol
system tab table tables tabs tagline take target task teal template templates ten tent terms text than thank
that the their them theme then there these they thing think third this those three through thursday tight
tile tiled time times title to today together tone too tool toolbar tools top total touch toward tracking
trade transform transparent travel trim true try tuesday turn tutorial two type typography under underline
undo ungroup uniform unit units up update upcoming upon urban us use used user using valid value vector
vertical very view viewer vip visit volume wait wall warm warmth warning was wave way we web website wednesday
week weekly weight welcome well were west what when where which while white who whole why wide width wild
will window winter wish wishing with within without word wordart words work workflow workshop workshops world
would wrap wrapping write writing year years yellow yes yet you your zoom
";

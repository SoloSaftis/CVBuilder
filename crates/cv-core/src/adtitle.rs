//! The job title from the ad as the CV's headline (to-do 181).
//!
//! Recruiters and applicant tracking systems filter on the job title first. The ad's title is
//! read into the target job ([`crate::import::read_ad`]); this says whether the headline shows
//! it, and what the headline becomes with it. The title is the headline for the job applied
//! for, never a title the person had in a past job, so nothing here touches the experience.
//! The HTML builder's `recruiter-checks.js` has the same rule (`titleShown`).
use std::sync::LazyLock;

use regex::Regex;

use crate::Project;
use crate::checks::normal;

/// Small words a title may have that a headline need not repeat («Leder for kundeservice»),
/// and the letters of gender marks («m/w/d»).
const FILLERS: &[&str] = &[
    "og", "and", "und", "och", "i", "in", "of", "for", "til", "av", "the", "a", "an", "en", "et", "ei", "de", "du", "la", "le", "y", "e", "ja", "für", "m", "w", "d", "f",
    "h", "x",
];

/// The longest title CVBuilder offers as a headline; a longer «title» is a sentence.
const LONGEST: usize = 100;

/// Whether the headline shows the title: every word of it, as a whole word, in any order.
/// «Prosjektleder | Bygg» shows «Prosjektleder», but «JavaScript-utvikler» does not show
/// «Java-utvikler», nor «Prosjektlederassistent» «Prosjektleder». An empty title is shown.
pub fn shows_title(headline: &str, title: &str) -> bool {
    let head = normal(headline);
    let head: Vec<&str> = head.split(' ').filter(|w| !w.is_empty()).collect();
    normal(title).split(' ').filter(|w| !w.is_empty() && !FILLERS.contains(w)).all(|w| head.contains(&w))
}

/// The headline with the ad's title in front. What follows the first separator («|», «·», «•»,
/// «–», «—» or « - ») stays, so «Teamleder | Smidig | Scrum» becomes «Prosjektleder | Smidig |
/// Scrum»; a headline without one is replaced; an empty one becomes the title.
pub fn with_title(headline: &str, title: &str) -> String {
    static SEPARATOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+[|·•–—]\s+|\s+-\s+").expect("regex"));
    let (head, title) = (headline.trim(), title.split_whitespace().collect::<Vec<_>>().join(" "));
    match SEPARATOR.find(head) {
        Some(m) => format!("{title}{}", &head[m.start()..]),
        None => title,
    }
}

/// What «Bruk annonsens tittel» offers for this CV: the title and the headline it gives, when
/// the target job has a title the headline does not show yet.
pub fn offer(p: &Project) -> Option<(String, String)> {
    let title = p.target.role.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() || title.chars().count() > LONGEST || shows_title(&p.candidate.headline, &title) {
        return None;
    }
    let headline = with_title(&p.candidate.headline, &title);
    (headline != p.candidate.headline).then_some((title, headline))
}

/// Puts the offered headline in; returns it, or `None` when there was nothing to offer.
pub fn apply(p: &mut Project) -> Option<String> {
    let (_, headline) = offer(p)?;
    p.candidate.headline = headline.clone();
    Some(headline)
}

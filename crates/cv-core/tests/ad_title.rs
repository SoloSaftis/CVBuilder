//! 181: the job title from the ad, read in every language the ad check knows, and used as the
//! CV's headline in one undoable click. All ads, people and employers here are made up.
use cv_core::checks::{self, Level};
use cv_core::{Project, adtitle, import};

/// (what the ad is, the ad text, the title it must give)
const ADS: &[(&str, &str, &str)] = &[
    (
        "Norwegian, title on line 1 (finn.no copy)",
        "Prosjektleder bygg\nFjordbyen Entreprenør AS\nFast stilling ∙ Heltid ∙ Bergen\n\nVi søker en strukturert prosjektleder som vil ta ansvar for fremdrift og økonomi i våre prosjekter.\n\nKvalifikasjoner\n- Utdanning innen bygg\n- Erfaring med prosjektstyring",
        "Prosjektleder bygg",
    ),
    (
        "Norwegian, labelled (NAV table copy)",
        "Om jobben\nStillingstittel\nSykepleier\nArbeidsgiver\nEksempel kommune\nType ansettelse\nFast, heltid 100%\n\nVi trenger sykepleiere til akuttmottaket.",
        "Sykepleier",
    ),
    (
        "Norwegian, title only inside the text",
        "Bli med på laget!\n\nVi søker nå en erfaren regnskapsfører til vårt kontor i Tromsø. Du vil jobbe med årsoppgjør og rådgivning for små bedrifter.\n\nSøknadsfrist: 1. mars",
        "Regnskapsfører",
    ),
    (
        "English, title on line 1 (LinkedIn copy)",
        "Senior Data Engineer\nNorthwind Analytics Ltd · London (Hybrid)\n\nAbout the job\nWe are looking for a data engineer who enjoys building reliable pipelines.\n\nRequirements\n- Python and SQL\n- Experience with Airflow",
        "Senior Data Engineer",
    ),
    (
        "English, labelled",
        "Job title: Customer Success Manager\nCompany: Example Software Inc.\nLocation: Remote\n\nYou will own the relationship with our largest customers.",
        "Customer Success Manager",
    ),
    (
        "English, title only inside the text",
        "Hello!\n\nOur clinic is growing, and we are looking for a dental hygienist to join a friendly team of six. You will see patients four days a week.\n\nHow to apply: send your CV.",
        "Dental hygienist",
    ),
    (
        "German, title on line 1 with (m/w/d)",
        "Projektleiter Elektrotechnik (m/w/d)\nMusterbau GmbH\nVollzeit · München\n\nIhre Aufgaben\n- Planung und Steuerung von Projekten\n\nIhr Profil\n- Abgeschlossenes Studium der Elektrotechnik",
        "Projektleiter Elektrotechnik",
    ),
    (
        "German, title only inside the text",
        "Über uns\n\nWir suchen ab sofort einen Industriemechaniker (m/w/d) für unser Werk in Bremen. Sie warten und reparieren unsere Anlagen.\n\nDas bringen Sie mit\n- Abgeschlossene Ausbildung",
        "Industriemechaniker",
    ),
    (
        "Swedish, labelled",
        "Tjänst: Systemutvecklare\nArbetsgivare: Exempel AB\nOrt: Göteborg\n\nVi söker dig som gillar att bygga webbtjänster.\n\nKvalifikationer\n- Erfarenhet av C#",
        "Systemutvecklare",
    ),
    (
        "Swedish, title only inside the text",
        "Om oss\n\nVi söker en undersköterska till vår avdelning för äldrevård i Uppsala. Du arbetar dag och kväll.\n\nKrav\n- Undersköterskeutbildning",
        "Undersköterska",
    ),
    (
        "Danish, title only inside the text",
        "Om os\n\nVi søger en bogholder til vores kontor i Aarhus, som kan tage sig af løn og moms.\n\nDu har\n- Erfaring med e-conomic",
        "Bogholder",
    ),
    (
        "Dutch, labelled",
        "Functie: Projectleider infra\nWerkgever: Voorbeeld BV\n\nFunctie-eisen\n- Hbo-diploma civiele techniek",
        "Projectleider infra",
    ),
    (
        "French, title on line 1 with H/F",
        "Chef de projet H/F\nExemple SA\nCDI · Lyon\n\nVos missions\n- Piloter les projets clients\n\nProfil recherché\n- Bac+5",
        "Chef de projet",
    ),
    (
        "Spanish, title only inside the text",
        "Sobre nosotros\n\nBuscamos un técnico de mantenimiento para nuestra planta de Valencia, con turnos de mañana.\n\nRequisitos\n- Formación profesional en electricidad",
        "Técnico de mantenimiento",
    ),
    (
        "Finnish, labelled",
        "Tehtävänimike: Myyntipäällikkö\nTyönantaja: Esimerkki Oy\n\nTehtävät\n- Asiakkuuksien hoito\n\nVaatimukset\n- Kokemusta B2B-myynnistä",
        "Myyntipäällikkö",
    ),
];

#[test]
fn the_title_is_read_from_ads_in_every_language_of_the_ad_check() {
    let mut wrong = Vec::new();
    for (what, text, title) in ADS {
        let ad = import::read_ad(text);
        if ad.role != *title {
            wrong.push(format!("{what}: got «{}», want «{title}»", ad.role));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn an_ad_without_a_title_gives_none() {
    for text in [
        // A list of tasks with no title and no «we are looking for a …».
        "Arbeidsoppgaver\n- Drift av servere\n- Brukerstøtte\n\nKvalifikasjoner\n- Erfaring med Linux",
        "Requirements\n- Five years of experience\n- Good English\n\nWe offer\n- A good pension",
        "Ihre Aufgaben\n- Kundenberatung\n- Angebotserstellung\n\nWir bieten\n- Flexible Arbeitszeiten",
        "Arbetsuppgifter\n- Kundservice per telefon\n\nVi erbjuder\n- Friskvårdsbidrag",
        "",
    ] {
        assert_eq!(import::read_ad(text).role, "", "{text:?}");
    }
}

#[test]
fn gender_marks_are_left_out_of_the_title() {
    for (raw, clean) in [
        ("Projektleiter (m/w/d)", "Projektleiter"),
        ("Softwareentwickler (w/m/d)", "Softwareentwickler"),
        ("Chef de projet H/F", "Chef de projet"),
        ("Data Scientist (f/m/x)", "Data Scientist"),
        ("Pflegefachkraft (all genders)", "Pflegefachkraft"),
        ("Elektriker", "Elektriker"),
        ("C/C++-utvikler", "C/C++-utvikler"),
    ] {
        assert_eq!(import::clean_title(raw), clean);
    }
    // A page's own job data (schema.org) gets the same cleaning.
    let html = r#"<html><script type="application/ld+json">{"@type":"JobPosting","title":"Lagerist (m/w/d)","hiringOrganization":{"name":"Muster GmbH"},"description":"<p>Wir suchen Verstärkung für unser Lager in Hamburg und freuen uns auf Ihre Bewerbung.</p>"}</script></html>"#;
    assert_eq!(import::ad_from_html(html).role, "Lagerist");
}

#[test]
fn a_hyphenated_heading_is_not_read_as_a_title() {
    // «Functie-eisen» (Dutch «requirements») starts with the label «Functie», but is a heading.
    let ad = import::read_ad("Functie-eisen\n- Rijbewijs B\n- Ervaring met AutoCAD");
    assert_eq!(ad.role, "");
}

#[test]
fn the_headline_shows_the_title_only_with_whole_words() {
    assert!(adtitle::shows_title("Prosjektleder | Bygg | Anlegg", "Prosjektleder"));
    assert!(adtitle::shows_title("Senior Data Engineer · Python", "senior data engineer"));
    assert!(adtitle::shows_title("Leder kundeservice", "Leder for kundeservice"));
    // Java is not JavaScript, and a longer word is not the title.
    assert!(!adtitle::shows_title("JavaScript-utvikler", "Java-utvikler"));
    assert!(!adtitle::shows_title("Prosjektlederassistent", "Prosjektleder"));
    assert!(!adtitle::shows_title("Teamleder | Bygg", "Prosjektleder"));
    assert!(!adtitle::shows_title("", "Prosjektleder"));
    assert!(adtitle::shows_title("", ""));
}

#[test]
fn the_title_goes_first_and_the_rest_of_the_headline_stays() {
    assert_eq!(adtitle::with_title("Teamleder | Smidig | Scrum", "Prosjektleder"), "Prosjektleder | Smidig | Scrum");
    assert_eq!(adtitle::with_title("Team lead – Agile", "Project manager"), "Project manager – Agile");
    assert_eq!(adtitle::with_title("Teamleder", "Prosjektleder"), "Prosjektleder");
    assert_eq!(adtitle::with_title("  ", "Prosjektleder"), "Prosjektleder");
    // A hyphen inside a word is not a separator.
    assert_eq!(adtitle::with_title("Back-end-utvikler", "Backend-utvikler"), "Backend-utvikler");
}

#[test]
fn the_offer_comes_only_when_the_headline_lacks_the_title() {
    let mut p = Project::example();
    p.target.role = "Prosjektleder".into();
    p.candidate.headline = "Prosjektkoordinator | Innkjøp | Kundeoppfølging".into();
    assert_eq!(adtitle::offer(&p), Some(("Prosjektleder".into(), "Prosjektleder | Innkjøp | Kundeoppfølging".into())));
    let jobs = p.experience.clone();
    assert_eq!(adtitle::apply(&mut p).as_deref(), Some("Prosjektleder | Innkjøp | Kundeoppfølging"));
    // The title is the headline for the job applied for: no past job is renamed.
    assert_eq!(p.experience, jobs);
    // Once it is there, there is nothing more to offer, and a second click changes nothing.
    assert_eq!(adtitle::offer(&p), None);
    assert_eq!(adtitle::apply(&mut p), None);
    // No title in the target job, or a sentence instead of a title: nothing to offer.
    p.target.role = " ".into();
    assert_eq!(adtitle::offer(&p), None);
    p.target.role = "a ".repeat(60);
    assert_eq!(adtitle::offer(&p), None);
}

fn audit(p: &Project) -> Vec<(Level, String, String)> {
    checks::audit(p, 1, 2026 * 12).0.into_iter().map(|c| (c.level, c.text, c.tip)).collect()
}

#[test]
fn the_checklist_says_what_the_ad_asks_for_and_what_the_headline_says() {
    let mut p = Project::example();
    p.target.role = "Prosjektleder".into();
    p.candidate.headline = "Teamleder | Bygg".into();
    let list = audit(&p);
    let at = list.iter().position(|(_, text, _)| text == "Annonsen gjelder «Prosjektleder», men overskriften din sier «Teamleder | Bygg»").unwrap_or_else(|| panic!("{list:#?}"));
    let (level, _, tip) = &list[at];
    assert_eq!(*level, Level::Warn);
    assert!(tip.contains("aldri som tittel på en jobb du har hatt"), "{tip}");
    // It is the first of the ad's checks: the keyword check comes after it.
    let keywords = list.iter().position(|(_, text, _)| text.contains("fagord fra annonsen")).expect("keyword check");
    assert!(at < keywords, "{list:#?}");

    // No headline: the same point says so, and «Faglig overskrift mangler» does not come twice.
    p.candidate.headline.clear();
    let list = audit(&p);
    assert!(list.iter().any(|(l, text, _)| *l == Level::Warn && text == "Annonsen gjelder «Prosjektleder», men CV-en har ingen overskrift ennå"), "{list:#?}");
    assert!(!list.iter().any(|(_, text, _)| text == "Faglig overskrift mangler"), "{list:#?}");

    // After «Bruk annonsens tittel» the point passes.
    adtitle::apply(&mut p);
    assert!(audit(&p).iter().any(|(l, text, _)| *l == Level::Pass && text == "Overskriften bruker annonsens tittel"));

    // A longer word that starts with the title is not the title (whole words, not prefixes).
    p.candidate.headline = "Prosjektlederassistent".into();
    assert!(audit(&p).iter().any(|(l, text, _)| *l == Level::Warn && text.starts_with("Annonsen gjelder «Prosjektleder»")));

    // Without a job title there is no title point, and a missing headline is said plainly.
    p.target.role.clear();
    p.candidate.headline.clear();
    let list = audit(&p);
    assert!(!list.iter().any(|(_, text, _)| text.starts_with("Annonsen gjelder") || text == "Overskriften bruker annonsens tittel"), "{list:#?}");
    assert!(list.iter().any(|(_, text, _)| text == "Faglig overskrift mangler"));
}

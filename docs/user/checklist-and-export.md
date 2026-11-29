# The checklist and downloading

[Back to the user guide](README.md)

![The recruiter checklist next to the CV](../../assets/screenshots/checklist.png)

## The checklist

Open the checklist with the **Checklist** tab at the top of the right-hand
panel, or with **AI → Checklist**. When something important is missing, the tab
shows a number, for example **Checklist · 3**.

The checklist has two parts.

### Before download

This card shows what should be fixed before you send the CV:

- **Missing or wrong details** (red), for example:
  - full name, email, phone, city and country, or professional headline missing,
  - an email address or phone number that does not look right,
  - no job title for the job you are applying to,
  - no job or education at all,
  - a job without employer, job title, start date, end date or bullet points,
  - an end date before the start date,
  - an education without end year,
  - a profile longer than 90 words,
  - a link that does not start with `https://`,
  - placeholders left in the text, such as `[number]`, `[insert]` or `<…>`,
  - "Show photo" is on, but there is no photo.
- **Too many pages** – if the CV is longer than recruiters advise.
- **Two columns** – if the design has two columns, a warning that older
  applicant tracking systems (ATS) may read them in the wrong order.
- **Weak colours** – if text or headings are too light to read well.

When all is well, it says "Everything required is filled in."

### Spell check

The **Spell check** card lists words in your CV that the dictionary for the
CV's language does not know. It works offline: nothing from the CV is sent
anywhere. No dictionary knows every name, technical term or compound word, so
treat the list as *possible* mistakes and check them yourself.

- Under each word you see where it is (profile, a job, a section) and up to
  four suggestions. Click a suggestion to put it in everywhere in the CV;
  **Undo** takes it back.
- **Ignore** hides the word until you close CVBuilder. **Add to my words**
  keeps it as correct for all your CVs on this computer (in `my-words.txt` in
  the data folder). **Forget my words** empties that list.
- Your name, email and web addresses, numbers, acronyms (such as ATS), words
  with a capital inside (such as JavaScript), employers, schools, skills and the
  words in the job ad are never listed.

English (US and UK), French and Spanish dictionaries come with CVBuilder. For
most other European languages, and some others, the card offers **Download the
dictionary**: it is fetched once from GitHub (1–20 MB, the size is shown) and
kept in the `dictionaries` folder in the data folder. On a computer without
internet, or for a language CVBuilder has no dictionary for, choose a Hunspell
dictionary yourself with **Choose a dictionary file …** (the `.dic` file, with
its `.aff` file next to it). Japanese, Chinese and Thai cannot be checked this
way. The card names each dictionary in use and its licence.

### Recruiter check

This part gives advice from recruiters and applicant tracking systems. It is
guidance, not a score. Each point is green (fine), orange (worth fixing) or blue
(a tip). It checks, among other things:

- contact details at the top as plain text, and a phone number with country code,
- a LinkedIn profile,
- a headline that uses the job's own words,
- a profile of 30–70 words,
- how many of the ad's keywords are in your CV (aim for 70% or more),
- at least 6 skills, sorted into groups,
- bullet points that are short, start with an action, and vary their first word,
- jobs that show a measurable result,
- no empty buzzwords,
- no personal data that does not belong in a CV (date of birth, ID number,
  marital status, religion, nationality),
- gaps of more than six months between jobs,
- a location for each job,
- the number of pages.

Under **Keywords from the ad** you see which keywords are found (green) and
missing (orange). See [Keywords](import-and-job-ads.md#keywords).

### Your own checklist

You can use a checklist of your own instead of the built-in recruiter check.
For example, a list your career adviser gave you.

At the top of the checklist:

- **Standard** – the built-in recruiter check.
- **My own** – your own list.
- **Edit** – add, change, move and delete points.
- **Load** – use a list from a `.cvchecklist.json` file.
- **Save as file** – save your list to share or keep it.

In the **My checklist** window, each point is one of these kinds:

- **I tick it myself** – you tick it off. The tick is saved with this CV.
- **The CV mentions …** – CVBuilder checks that a word is in the CV. Separate
  several words with `/`.
- **The CV does not mention …** – CVBuilder checks that a word is *not* there.
- **At most this many pages** – the CV must not be longer.
- **The field is filled in** – a field such as name, headline, LinkedIn, photo
  or the job title must be filled in.

**Start from an example** gives you a list to build on. A list can have up to
100 points.

The **Before download** card is always shown, also with your own checklist.

## Downloading your CV

You can download from **File**, or from the **Download** group at the right end
of the **Home** tab, where **Download PDF** is the blue button:

- **Download PDF** – a PDF with real, searchable text. This is the form
  applicant tracking systems read most reliably.
- **Download Word** – a Word file (`.docx`), for portals and recruiters that ask
  for Word.
- **Copy text** (in the same group, or **File → Copy the CV as text**) – copies the CV as plain text,
  for job portals that ask you to paste your CV into a box.
- **File → Export as JSON Resume** – the CV in an open format other CV tools
  read. See [From Europass or JSON Resume](import-and-job-ads.md#from-europass-or-json-resume).

### Accessible, clean files

- The PDF is tagged for screen readers (PDF/UA-1): your name is the main
  heading, each section a heading under it, and bullet points a real list. It
  also says which language the CV is written in, so a screen reader reads it
  in the right voice.
- Your photo is described as your name.
- The file's properties (title, author, subject) hold only what is in the CV:
  the title is "Your name – CV" and the author is your name. The employer's
  name is not put in the file's properties.

### What happens when you click download

Downloading always works. Before the file is saved, CVBuilder shows a short
window:

- **If something important is missing**, it says **Something important is
  missing from the CV** and lists what. You can:
  - **Download anyway** – save the file as it is,
  - **Show checklist** – go and fix it first,
  - **Cancel**.
- **If all is filled in**, it asks **Is everything in the CV correct?** and
  reminds you to read it through one last time: name, contact details, dates,
  and that everything is true – including what the AI wrote. Click
  **Yes, download**.

When you confirm, CVBuilder does not ask again for this CV until you change
something.

Then you choose where to save the file. CVBuilder suggests a name made from your
name, "CV" and the employer, for example `Kari_Nordmann_CV_Acme_en.pdf`.

### Before you send it

- Open the PDF and check every page.
- Open the Word file in Word and check the page breaks before you send it.
- If your CV is written in Arabic, Hebrew, Hindi or another script whose
  letters are joined or reordered, send the **Word** file to systems that read
  text. See [Troubleshooting](troubleshooting.md#copying-text-from-a-pdf-gives-scrambled-letters).

## Filling in an application form

Most applications end in an online form that asks for the CV again, field by
field, and then asks a few questions that decide whether anyone reads it. Open
**Application form** from the **Home** tab, from **File**, or as the third tab
in the panel on the right.

- **The CV, one field at a time.** Name, email, phone, LinkedIn, each job
  (title, employer, location, from, to, description), each education, course,
  your skills and languages. Click the copy button next to a field and paste it
  into the form. The button says **Copied** for a moment.
- **Date format.** Choose the format the portal wants: `09/2021`, `2021-09`,
  `09.2021` or just the year. A current job's end date is copied as "now" in
  the CV's language.
- **Bullet before each line.** Tick it if you want the description of a job
  copied with a "•" before each line.

### My ready answers

Under **My ready answers** you write, once, short answers to the questions
portals often ask: work permit or citizenship, driving licence, notice period,
earliest start date, salary expectation, references, security clearance, and
whether you can relocate or travel. **+ Add your own question** adds more. Each
answer has its own copy button.

If you have pasted the job ad, CVBuilder checks it for these questions and says,
for example, **The ad mentions "Driving licence". Your answer: B**.

The ready answers describe you, not one CV, so they are kept in the data folder
on this computer only: not in the CV file, not in the CV, and they are never
sent to an AI. On a shared computer, click **Delete all answers** when you are
done.

## Preparing for the interview

**File → Prepare for the interview**, or **Interview** on the **Home** tab,
opens a sheet of what an interviewer is likely to ask about. It is made from
your CV and the job ad, without AI:

- the claims in your CV that carry a number or a result, such as "cut waiting
  times by 20 %";
- what the ad asks for (its must-haves and nice-to-haves), and where your CV
  shows it, only lists it, or does not show it;
- gaps: what the ad asks for that the CV does not show, and more than six
  months without a job;
- the questions almost every interview has, such as why this job.

Under each question is a **Notes** box for what you want to say. The notes are
kept on this computer only: not in the CV file, not in the CV, and never sent to
an AI. They belong to this CV and this job, so notes for one application never
show on another. **Delete the notes** clears this sheet; **Delete all notes …**
clears them for every CV and job.

- **Copy as text** copies the sheet with your notes, for a document or an email
  to yourself.
- **Save as PDF …** saves the sheet to print, with a line to write on under
  each question.
- With an AI connected, **Practise in the AI chat** lets the AI ask the
  questions one at a time and give short feedback. Your notes are not sent, and
  the CV does not change.

## Page layout

The **Layout** tab sets up the page, like in Word. Everything is saved with the
CV and shows in the preview right away.

### Page setup

- **Margins** – **Normal · 17 mm** (fits most CVs), **Narrow · 12.7 mm**,
  **Moderate · 19 / 25 mm**, **Wide · 25.4 mm**, or **Custom margins** in
  millimetres (5–40 mm).
- **Size** – **A4** (Europe and most of the world), **US Letter** or
  **US Legal** (USA and Canada).
- **Columns** – **As designed**, **One column (best for ATS)**, or two columns
  with a sidebar on the left or right. The sidebar gets contact details, skills,
  languages, courses and interests. Two columns can look good, but older
  applicant tracking systems may read them in the wrong order.

### Pages

- **New page** – choose sections that should start at the top of a new page
  (**Before**), or that should be followed by a page break (**After**). Use this
  so a section is not split badly. **Remove all page breaks** lets the sections
  flow freely again.
- **The page count and page target** – the tab shows how many pages the CV has
  now and how many are recommended, for example "2 pages · recommended 2".
  - One page is recommended for a short career (at most two jobs and less than
    about three years of work).
  - Two pages are recommended for most people.
  - There is no hard limit. The text turns orange or red when the CV is longer
    than recommended.

### Text and spacing

- **Smaller text / Larger text** (− and +) – change all text sizes in steps of
  half a point.
- **Spacing** – **Tight** (fits more), **Normal** or **Airy** (easier to read
  when the CV is short).
- **Reset** – back to the standard page setup.

To fit more on each page, you can also choose the design **Kompakt** (Compact).
See [Designs and colours](designs-and-colours.md).

## Next step

[Designs and colours](designs-and-colours.md)

use frontier_data::role_resumes::{
    ROLE_RESUMES, RoleResume, RoleResumeEducation, RoleResumeExperience, RoleResumeId,
    RoleResumeProject, RoleResumeSkillGroup,
};
use frontier_data::{
    FULL_RESUME, RECRUITER_SUMMARY, ResumeContent, SITE_ASSETS, SITE_IDENTITY_DATA, SITE_URLS,
};
use std::path::{Path, PathBuf};

pub const PAGE_WIDTH: f64 = 612.0;
pub const PAGE_HEIGHT: f64 = 792.0;
pub const MARGIN: f64 = 36.0;
pub const CONTENT_WIDTH: f64 = PAGE_WIDTH - MARGIN * 2.0;
const BOTTOM_LIMIT: f64 = 48.0;

pub type Rgb = [f64; 3];

pub const INK: Rgb = [0.1, 0.1, 0.12];
pub const BODY: Rgb = [0.2, 0.2, 0.24];
pub const MUTED: Rgb = [0.4, 0.4, 0.45];
pub const LINK: Rgb = [0.05, 0.3, 0.7];
pub const ACCENT: Rgb = [0.9, 0.5, 0.0];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontKey {
    Regular,
    Bold,
    Italic,
}

impl FontKey {
    fn resource(&self) -> &'static str {
        match self {
            Self::Regular => "F1",
            Self::Bold => "F2",
            Self::Italic => "F3",
        }
    }
}

const HELVETICA: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

const HELVETICA_BOLD: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722, 722, 667,
    611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 333, 278, 333, 584, 556, 333, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556,
    278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
];

pub fn to_ascii(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\u{2018}' | '\u{2019}' | '\u{201B}' => out.push('\''),
            '\u{201C}' | '\u{201D}' => out.push('"'),
            '\u{2013}' | '\u{2014}' | '\u{2212}' => out.push('-'),
            '\u{00B7}' => out.push('|'),
            '\u{2022}' => out.push('*'),
            '\u{2192}' => out.push_str("->"),
            '\u{2264}' => out.push_str("<="),
            '\u{2265}' => out.push_str(">="),
            '\u{00A0}' => out.push(' '),
            c if ('\x20'..='\x7E').contains(&c) => out.push(c),
            _ => out.push('?'),
        }
    }
    out
}

fn escape_pdf_string(value: &str) -> String {
    to_ascii(value)
        .replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)")
}

pub fn measure(text: &str, size: f64, font: FontKey) -> f64 {
    let table = if font == FontKey::Bold {
        &HELVETICA_BOLD
    } else {
        &HELVETICA
    };
    let mut width: u32 = 0;
    for b in to_ascii(text).bytes() {
        let adv = if (32..=126).contains(&b) {
            u32::from(table[(b - 32) as usize])
        } else {
            556
        };
        width += adv;
    }
    (f64::from(width) * size) / 1000.0
}

pub fn wrap(text: &str, size: f64, width: f64, font: FontKey) -> Vec<String> {
    let ascii = to_ascii(text);
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in ascii.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if measure(&candidate, size, font) <= width || line.is_empty() {
            line = candidate;
        } else {
            lines.push(line);
            line = word.to_string();
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

#[derive(Debug, Clone)]
struct Annotation {
    page: usize,
    rect: [f64; 4],
    uri: String,
}

pub struct PdfBuilder {
    pages: Vec<String>,
    annotations: Vec<Annotation>,
    current: usize,
    y: f64,
}

impl Default for PdfBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfBuilder {
    pub fn new() -> Self {
        let mut builder = Self {
            pages: Vec::new(),
            annotations: Vec::new(),
            current: 0,
            y: 0.0,
        };
        builder.start_page();
        builder
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    pub fn cursor(&self) -> f64 {
        self.y
    }

    fn start_page(&mut self) {
        let header = format!(
            "{} {} {} rg {} {} {} 2 re f\n",
            ACCENT[0],
            ACCENT[1],
            ACCENT[2],
            MARGIN,
            PAGE_HEIGHT - 50.0,
            CONTENT_WIDTH
        );
        self.pages.push(header);
        self.current = self.pages.len() - 1;
        self.y = PAGE_HEIGHT - MARGIN - 18.0;
    }

    pub fn ensure(&mut self, height: f64) {
        if self.y - height < BOTTOM_LIMIT {
            self.start_page();
        }
    }

    pub fn space(&mut self, height: f64) {
        self.y -= height;
    }

    pub fn move_to(&mut self, y: f64) {
        self.y = y;
    }

    fn emit(&mut self, source: &str) {
        self.pages[self.current].push_str(source);
    }

    pub fn text(&mut self, value: &str, x: f64, y: f64, font: FontKey, size: f64, color: Rgb) {
        let escaped = escape_pdf_string(value);
        let cmd = format!(
            "BT /{} {} Tf {} {} {} rg 1 0 0 1 {} {} Tm ({}) Tj ET\n",
            font.resource(),
            size,
            color[0],
            color[1],
            color[2],
            x,
            y,
            escaped
        );
        self.emit(&cmd);
    }

    pub fn text_right(&mut self, value: &str, y: f64, font: FontKey, size: f64, color: Rgb) {
        let width = measure(value, size, font);
        self.text(value, PAGE_WIDTH - MARGIN - width, y, font, size, color);
    }

    pub fn rule(&mut self, y: f64, color: Rgb, line_width: f64) {
        let cmd = format!(
            "{} w {} {} {} RG {} {} m {} {} l S\n",
            line_width,
            color[0],
            color[1],
            color[2],
            MARGIN,
            y,
            PAGE_WIDTH - MARGIN,
            y
        );
        self.emit(&cmd);
    }

    pub fn link(&mut self, value: &str, x: f64, y: f64, size: f64, uri: &str, font: FontKey) {
        let width = measure(value, size, font);
        self.text(value, x, y, font, size, LINK);
        let cmd = format!(
            "0.6 w {} {} {} RG {} {} m {} {} l S\n",
            LINK[0],
            LINK[1],
            LINK[2],
            x,
            y - 1.4,
            x + width,
            y - 1.4
        );
        self.emit(&cmd);
        self.annotations.push(Annotation {
            page: self.current,
            rect: [x, y - 2.0, x + width, y + size],
            uri: uri.to_string(),
        });
    }

    pub fn paragraph(
        &mut self,
        value: &str,
        font: FontKey,
        size: f64,
        color: Rgb,
        indent: f64,
        after: f64,
    ) -> usize {
        let width = CONTENT_WIDTH - indent;
        let line_height = size * 1.32;
        let lines = wrap(value, size, width, font);
        let count = lines.len();
        for line in lines {
            self.ensure(line_height);
            self.text(&line, MARGIN + indent, self.y, font, size, color);
            self.y -= line_height;
        }
        self.y -= after;
        count
    }

    pub fn bullet(&mut self, value: &str, size: f64, indent: f64, after: f64) {
        let width = CONTENT_WIDTH - indent - 8.0;
        let line_height = size * 1.32;
        let lines = wrap(value, size, width, FontKey::Regular);
        for (idx, line) in lines.into_iter().enumerate() {
            self.ensure(line_height);
            if idx == 0 {
                self.text("-", MARGIN + indent, self.y, FontKey::Regular, size, BODY);
            }
            self.text(
                &line,
                MARGIN + indent + 8.0,
                self.y,
                FontKey::Regular,
                size,
                BODY,
            );
            self.y -= line_height;
        }
        self.y -= after;
    }

    pub fn section(&mut self, title: &str) {
        self.ensure(46.0);
        self.y -= 6.0;
        self.text(title, MARGIN, self.y, FontKey::Bold, 10.0, INK);
        self.y -= 5.0;
        self.rule(self.y, ACCENT, 1.4);
        self.y -= 13.0;
    }

    pub fn build(self) -> Vec<u8> {
        let page_count = self.pages.len();
        let font_base = 3 + page_count * 2;
        let annot_base = font_base + 3;

        let mut objects: Vec<String> = Vec::new();
        objects.push("<< /Type /Catalog /Pages 2 0 R >>".to_string());
        let kids: Vec<String> = (0..page_count).map(|i| format!("{} 0 R", 3 + i)).collect();
        objects.push(format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            page_count
        ));

        for idx in 0..page_count {
            let annots: Vec<String> = self
                .annotations
                .iter()
                .enumerate()
                .filter(|(_, a)| a.page == idx)
                .map(|(order, _)| format!("{} 0 R", annot_base + order))
                .collect();
            let annots_ref = if annots.is_empty() {
                String::new()
            } else {
                format!(" /Annots [{}]", annots.join(" "))
            };
            objects.push(format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Contents {} 0 R /Resources << /Font << /F1 {} 0 R /F2 {} 0 R /F3 {} 0 R >> >>{annots_ref} >>",
                3 + page_count + idx,
                font_base,
                font_base + 1,
                font_base + 2
            ));
        }

        for page in &self.pages {
            objects.push(format!(
                "<< /Length {} >>\nstream\n{}\nendstream",
                page.len(),
                page
            ));
        }

        objects.push(
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
                .to_string(),
        );
        objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_string());
        objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Oblique /Encoding /WinAnsiEncoding >>".to_string());

        for annot in &self.annotations {
            let escaped_uri = escape_pdf_string(&annot.uri);
            objects.push(format!(
                "<< /Type /Annot /Subtype /Link /Rect [{} {} {} {}] /Border [0 0 0] /A << /S /URI /URI ({}) >> >>",
                annot.rect[0], annot.rect[1], annot.rect[2], annot.rect[3], escaped_uri
            ));
        }

        let header = b"%PDF-1.4\n";
        let mut out = Vec::with_capacity(16 * 1024);
        out.extend_from_slice(header);
        let mut xref = vec!["0000000000 65535 f \n".to_string()];

        for (index, obj) in objects.iter().enumerate() {
            xref.push(format!("{:010} 00000 n \n", out.len()));
            let entry = format!("{} 0 obj\n{obj}\nendobj\n", index + 1);
            out.extend_from_slice(entry.as_bytes());
        }

        let xref_offset = out.len();
        let trailer = format!(
            "xref\n0 {}\n{}trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            objects.len() + 1,
            xref.concat(),
            objects.len() + 1,
            xref_offset
        );
        out.extend_from_slice(trailer.as_bytes());
        out
    }
}

struct ContactSegment {
    text: String,
    uri: Option<String>,
}

fn contact_segments() -> Vec<ContactSegment> {
    let email = &SITE_IDENTITY_DATA.social.email;
    let github = &SITE_IDENTITY_DATA.social.github;
    let linkedin = &SITE_IDENTITY_DATA.social.linkedin;
    let origin = &SITE_URLS.production_origin;
    vec![
        ContactSegment {
            text: "Trichy, Tamil Nadu, India".to_string(),
            uri: None,
        },
        ContactSegment {
            text: "+91 9500980297".to_string(),
            uri: None,
        },
        ContactSegment {
            text: email.clone(),
            uri: Some(format!("mailto:{email}")),
        },
        ContactSegment {
            text: github.replace("https://", ""),
            uri: Some(github.clone()),
        },
        ContactSegment {
            text: origin.replace("https://", ""),
            uri: Some(origin.to_string()),
        },
        ContactSegment {
            text: linkedin.replace("https://www.", ""),
            uri: Some(linkedin.clone()),
        },
    ]
}

fn draw_header(pdf: &mut PdfBuilder, headline: &str) {
    let top = PAGE_HEIGHT - 40.0;
    pdf.text(
        &SITE_IDENTITY_DATA.name,
        MARGIN,
        top,
        FontKey::Bold,
        20.0,
        INK,
    );
    pdf.text(headline, MARGIN, top - 19.0, FontKey::Bold, 8.4, LINK);

    let size = 8.0;
    let mut y = top - 34.0;
    let mut x = MARGIN;
    let separator = "   *   ";
    for (index, segment) in contact_segments().iter().enumerate() {
        if index > 0 {
            let sep_w = measure(separator, size, FontKey::Regular);
            if x + sep_w + measure(&segment.text, size, FontKey::Regular) > MARGIN + CONTENT_WIDTH {
                y -= 11.0;
                x = MARGIN;
            } else {
                pdf.text(separator, x, y, FontKey::Regular, size, MUTED);
                x += sep_w;
            }
        }
        if let Some(ref uri) = segment.uri {
            pdf.link(&segment.text, x, y, size, uri, FontKey::Regular);
        } else {
            pdf.text(&segment.text, x, y, FontKey::Regular, size, MUTED);
        }
        x += measure(&segment.text, size, FontKey::Regular);
    }

    pdf.rule(y - 9.0, ACCENT, 1.2);
    pdf.move_to(y - 24.0);
}

fn draw_skills(pdf: &mut PdfBuilder, skills: &[RoleResumeSkillGroup]) {
    pdf.section("TECHNICAL SKILLS");
    for group in skills {
        pdf.ensure(26.0);
        pdf.text(&group.label, MARGIN, pdf.cursor(), FontKey::Bold, 8.4, INK);
        pdf.space(10.4);
        pdf.paragraph(&group.items, FontKey::Regular, 8.2, BODY, 10.0, 2.5);
    }
}

fn draw_experience(pdf: &mut PdfBuilder, experience: &[RoleResumeExperience]) {
    pdf.section("EXPERIENCE");
    for role in experience {
        pdf.ensure(40.0);
        pdf.text(
            &role.organization,
            MARGIN,
            pdf.cursor(),
            FontKey::Bold,
            9.0,
            INK,
        );
        pdf.text_right(&role.period, pdf.cursor(), FontKey::Regular, 8.2, MUTED);
        pdf.space(10.6);
        pdf.text(&role.role, MARGIN, pdf.cursor(), FontKey::Italic, 8.6, LINK);
        pdf.space(11.6);
        for bullet in &role.bullets {
            pdf.bullet(bullet, 8.4, 6.0, 0.0);
        }
        pdf.space(4.0);
    }
}

fn draw_projects(pdf: &mut PdfBuilder, projects: &[RoleResumeProject], heading: &str) {
    pdf.section(heading);
    for project in projects {
        pdf.ensure(38.0);
        pdf.text(&project.name, MARGIN, pdf.cursor(), FontKey::Bold, 8.8, INK);
        let focus = format!("|  {}", project.focus);
        let name_w = measure(&project.name, 8.8, FontKey::Bold);
        let focus_fits =
            name_w + 10.0 + measure(&focus, 8.2, FontKey::Italic) + 44.0 < CONTENT_WIDTH;
        if focus_fits {
            pdf.text(
                &focus,
                MARGIN + name_w + 8.0,
                pdf.cursor(),
                FontKey::Italic,
                8.2,
                LINK,
            );
            pdf.text_right(&project.year, pdf.cursor(), FontKey::Regular, 8.0, MUTED);
            pdf.space(11.0);
        } else {
            pdf.text_right(&project.year, pdf.cursor(), FontKey::Regular, 8.0, MUTED);
            pdf.space(10.6);
            pdf.text(
                &focus,
                MARGIN + 4.0,
                pdf.cursor(),
                FontKey::Italic,
                8.2,
                LINK,
            );
            pdf.space(11.0);
        }
        for bullet in &project.bullets {
            pdf.bullet(bullet, 8.4, 6.0, 0.0);
        }
        pdf.space(3.0);
    }
}

fn draw_education(pdf: &mut PdfBuilder, education: &RoleResumeEducation) {
    pdf.section("EDUCATION & LEADERSHIP");
    pdf.ensure(34.0);
    pdf.text(
        &education.institution,
        MARGIN,
        pdf.cursor(),
        FontKey::Bold,
        9.0,
        INK,
    );
    pdf.text_right(
        &education.period,
        pdf.cursor(),
        FontKey::Regular,
        8.2,
        MUTED,
    );
    pdf.space(10.6);
    pdf.text(
        &education.program,
        MARGIN,
        pdf.cursor(),
        FontKey::Regular,
        8.6,
        BODY,
    );
    pdf.space(10.6);
    pdf.paragraph(
        &education.leadership,
        FontKey::Regular,
        8.2,
        MUTED,
        0.0,
        2.0,
    );
}

pub fn render_resume_pdf(
    headline: &str,
    summary: &str,
    skills: &[RoleResumeSkillGroup],
    experience: &[RoleResumeExperience],
    projects: &[RoleResumeProject],
    education: &RoleResumeEducation,
    projects_heading: &str,
) -> Vec<u8> {
    let mut pdf = PdfBuilder::new();
    draw_header(&mut pdf, headline);
    pdf.section("PROFESSIONAL SUMMARY");
    pdf.paragraph(summary, FontKey::Regular, 8.6, BODY, 0.0, 2.0);
    draw_skills(&mut pdf, skills);
    draw_experience(&mut pdf, experience);
    draw_projects(&mut pdf, projects, projects_heading);
    draw_education(&mut pdf, education);
    pdf.build()
}

pub fn render_role_resume_pdf(resume: &RoleResume) -> Vec<u8> {
    let heading = match resume.id {
        RoleResumeId::AiMl => "SELECTED AI/ML PROJECTS",
        RoleResumeId::SoftwareEngineering => "SELECTED ENGINEERING PROJECTS",
    };
    render_resume_pdf(
        &resume.headline,
        &resume.summary,
        &resume.skills,
        &resume.experience,
        &resume.projects,
        &resume.education,
        heading,
    )
}

pub fn render_full_resume_pdf() -> Vec<u8> {
    let r: &ResumeContent = &FULL_RESUME;
    render_resume_pdf(
        &r.headline,
        &r.summary,
        &r.skills,
        &r.experience,
        &r.projects,
        &r.education,
        "SELECTED ENGINEERING PROJECTS",
    )
}

fn draw_inline_summary_section(pdf: &mut PdfBuilder, title: &str) {
    pdf.ensure(34.0);
    pdf.space(3.0);
    pdf.text(title, MARGIN, pdf.cursor(), FontKey::Bold, 9.2, INK);
    pdf.space(4.0);
    pdf.rule(pdf.cursor(), ACCENT, 1.2);
    pdf.space(11.0);
}

pub fn render_recruiter_summary_pdf() -> Result<Vec<u8>, String> {
    let s = &*RECRUITER_SUMMARY;
    let mut pdf = PdfBuilder::new();
    draw_header(&mut pdf, &s.headline);
    let c = pdf.cursor();
    pdf.move_to(c + 7.0);
    pdf.text(
        &s.domain_edge,
        MARGIN,
        pdf.cursor(),
        FontKey::Italic,
        7.8,
        MUTED,
    );
    pdf.space(11.0);

    draw_inline_summary_section(&mut pdf, "AVAILABILITY & HIRING SNAPSHOT");
    for item in &s.hiring_snapshot {
        pdf.paragraph(
            &format!("{}: {}", item.label, item.value),
            FontKey::Regular,
            7.9,
            BODY,
            0.0,
            1.0,
        );
    }

    draw_inline_summary_section(&mut pdf, "ROLE PRIORITY (STRONGEST EVIDENCE FIRST)");
    for (index, role) in s.roles.iter().enumerate() {
        pdf.paragraph(
            &format!(
                "#{} {} ({}): {}",
                index + 1,
                role.label,
                role.tier.as_str(),
                role.note
            ),
            FontKey::Regular,
            7.8,
            BODY,
            0.0,
            1.2,
        );
    }

    draw_inline_summary_section(&mut pdf, "EXPERIENCE & EDUCATION");
    pdf.text(
        &s.experience.organization,
        MARGIN,
        pdf.cursor(),
        FontKey::Bold,
        8.6,
        INK,
    );
    pdf.text_right(
        &s.experience.period,
        pdf.cursor(),
        FontKey::Regular,
        7.9,
        MUTED,
    );
    pdf.space(9.6);
    pdf.text(
        &s.experience.role,
        MARGIN,
        pdf.cursor(),
        FontKey::Italic,
        8.1,
        LINK,
    );
    pdf.space(10.2);
    for bullet in &s.experience.bullets {
        pdf.bullet(bullet, 7.8, 6.0, 0.5);
    }
    pdf.space(2.0);
    pdf.text(
        &s.education.institution,
        MARGIN,
        pdf.cursor(),
        FontKey::Bold,
        8.5,
        INK,
    );
    pdf.text_right(
        &s.education.period,
        pdf.cursor(),
        FontKey::Regular,
        7.9,
        MUTED,
    );
    pdf.space(9.6);
    pdf.text(
        &s.education.program,
        MARGIN,
        pdf.cursor(),
        FontKey::Regular,
        8.0,
        BODY,
    );
    pdf.space(9.6);
    pdf.paragraph(
        &s.education.leadership,
        FontKey::Regular,
        7.7,
        MUTED,
        0.0,
        1.0,
    );

    draw_inline_summary_section(&mut pdf, "TECHNICAL SKILLS");
    for group in &s.skills {
        pdf.paragraph(
            &format!("{}: {}", group.label, group.items),
            FontKey::Regular,
            7.7,
            BODY,
            0.0,
            1.0,
        );
    }

    draw_inline_summary_section(&mut pdf, "TOP 3 PROJECTS");
    for project in &s.top_projects {
        pdf.text(
            &format!("{} ({})", project.title, project.year),
            MARGIN,
            pdf.cursor(),
            FontKey::Bold,
            8.3,
            INK,
        );
        if let Some(ref repo) = project.repository {
            let repo_label = repo.replace("https://", "");
            let w = measure(&repo_label, 7.6, FontKey::Regular);
            pdf.link(
                &repo_label,
                MARGIN + CONTENT_WIDTH - w,
                pdf.cursor(),
                7.6,
                repo,
                FontKey::Regular,
            );
        }
        pdf.space(9.4);
        pdf.paragraph(
            &format!(
                "{} - {} [{}]",
                project.tagline,
                project.summary,
                project.stack.join(", ")
            ),
            FontKey::Regular,
            7.7,
            BODY,
            6.0,
            2.0,
        );
    }

    pdf.space(4.0);
    let footer_prefix = "Interactive summary & role-specific resumes: ";
    let summary_page_url = format!("{}/summary", SITE_URLS.production_origin);
    pdf.text(
        footer_prefix,
        MARGIN,
        pdf.cursor(),
        FontKey::Italic,
        7.5,
        MUTED,
    );
    pdf.link(
        &summary_page_url,
        MARGIN + measure(footer_prefix, 7.5, FontKey::Regular),
        pdf.cursor(),
        7.5,
        &summary_page_url,
        FontKey::Regular,
    );

    if pdf.page_count() != 1 {
        return Err(format!(
            "Expected 1-page recruiter summary PDF, got {} pages",
            pdf.page_count()
        ));
    }

    Ok(pdf.build())
}

pub fn write_all_pdfs(out_dir: &Path) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("Failed to create PDF output directory: {e}"))?;
    let mut written = Vec::with_capacity(ROLE_RESUMES.len() + 2);

    for resume in ROLE_RESUMES.iter() {
        let bytes = render_role_resume_pdf(resume);
        let out_path = out_dir.join(&resume.file_name);
        std::fs::write(&out_path, bytes)
            .map_err(|e| format!("Failed to write {}: {e}", out_path.display()))?;
        written.push(out_path);
    }

    let full_bytes = render_full_resume_pdf();
    let full_name = SITE_ASSETS.resume_pdf.trim_start_matches('/');
    let full_path = out_dir.join(full_name);
    std::fs::write(&full_path, full_bytes)
        .map_err(|e| format!("Failed to write {}: {e}", full_path.display()))?;
    written.push(full_path);

    let summary_bytes = render_recruiter_summary_pdf()?;
    let summary_name = SITE_ASSETS.summary_pdf.trim_start_matches('/');
    let summary_path = out_dir.join(summary_name);
    std::fs::write(&summary_path, summary_bytes)
        .map_err(|e| format!("Failed to write {}: {e}", summary_path.display()))?;
    written.push(summary_path);

    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::{FontKey, PdfBuilder, render_full_resume_pdf};

    #[test]
    fn link_uris_escape_parentheses_and_backslashes() {
        let mut pdf = PdfBuilder::new();
        pdf.link(
            "link",
            36.0,
            700.0,
            9.0,
            "https://example.test/path\\segment(1)",
            FontKey::Regular,
        );
        let bytes = pdf.build();
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            text.contains("/URI (https://example.test/path\\\\segment\\(1\\))"),
            "Expected escaped URI in PDF output, got:\n{text}"
        );
    }

    #[test]
    fn canonical_full_resume_pdf_byte_length_is_preserved() {
        let bytes = render_full_resume_pdf();
        assert_eq!(bytes.len(), 13592);
    }
}

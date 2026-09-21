use printpdf::{
    BuiltinFont, Color, ColorBits, ColorSpace, Image, ImageFilter, ImageTransform, ImageXObject,
    IndirectFontRef, Line, Mm, PdfDocument, PdfDocumentReference, PdfLayerReference, Point,
    Polygon, PolygonMode, Px, Rgb,
    image_crate::{ColorType, codecs::jpeg::JpegEncoder, io::Reader as ImageReader},
};
use rand::distributions::WeightedIndex;
use rand::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const CASE_COUNT: usize = 10;
const OUTPUT_ROOT: &str = "rendered_forms/id_date_batch";
const QUESTIONNAIRE_ID: &str = "parkinson-clinical-packet";
const PAGE_WIDTH_PT: f64 = 595.276;
const PAGE_HEIGHT_PT: f64 = 841.89;
const PAGE_WIDTH_MM: f32 = 210.0;
const PAGE_HEIGHT_MM: f32 = 297.0;
const PAGE_PREVIEW_DIR: &str = "templates/page_previews_cleaned";
const PRAE2_PAGE_PREVIEW_DIR: &str = "templates/prae2_page_previews";

#[derive(Clone, Copy, PartialEq)]
enum TemplateSet {
    Standard,
    Prae2,
}

impl TemplateSet {
    fn from_env() -> Self {
        match env::var("FHIR_TEMPLATE_SET")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "prae2" | "prae-op-2" | "prae_op_2" => Self::Prae2,
            _ => Self::Standard,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Prae2 => "prae2",
        }
    }
}

#[derive(Clone, Copy)]
struct SimpleDate {
    year: i32,
    month: u32,
    day: u32,
}

impl SimpleDate {
    fn new(year: i32, month: u32, day: u32) -> Self {
        Self { year, month, day }
    }

    fn add_days(self, days: i64) -> Self {
        civil_from_days(days_from_civil(self.year, self.month, self.day) + days)
    }

    fn format(self) -> String {
        format!("{:02}.{:02}.{:04}", self.day, self.month, self.year)
    }
}

#[derive(Clone)]
struct DbsSystem {
    name: &'static str,
    weight: u32,
    program_numbers: &'static [u32],
    polarities: &'static [&'static str],
    contacts: &'static [&'static str],
    contact_suffixes: &'static [&'static str],
    pulse_widths: &'static [u32],
    frequencies: &'static [u32],
    amplitude_min: f64,
    amplitude_max: f64,
    circle_stn: bool,
}

#[derive(Clone, Copy)]
struct HandwritingProfile {
    font: usize,
    size_min: f64,
    size_max: f64,
}

#[derive(Serialize)]
struct CaseRecord {
    case_number: String,
    case_id: String,
    patient_name: String,
    patient_address: String,
    patient_phone: String,
    referring_doctor: String,
    exam_date: String,
    examiner: String,
    op_date: String,
    birth_date: String,
    motilium_time: String,
    t1_time: String,
    madopar_dose_mg: String,
    madopar_time: String,
    t2_time: String,
    motor_scores_done: String,
    moca_done: String,
    mattis_done: String,
    patient_questionnaires_done: String,
    medication_plan_done: String,
    dbs_system: String,
    program_number: String,
    left_polarity: String,
    right_polarity: String,
    left_contact: String,
    right_contact: String,
    left_pulse_width_us: String,
    right_pulse_width_us: String,
    left_frequency_hz: String,
    right_frequency_hz: String,
    left_amplitude_ma: String,
    right_amplitude_ma: String,
    circle_stn: String,
    circle_prae_op: String,
    moca_score: String,
    mattis_score: String,
    handwriting_font: String,
    handwriting_profile: String,
    handwriting_size_scale: String,
    pen_color: String,
    stroke_style: StrokeStyle,
    page2_summary: Page2SummaryData,
    fog: FogData,
    mds: MdsData,
    mds_part_iv: MdsPartIvData,
}

#[derive(Serialize)]
struct StrokeStyle {
    slant: f64,
    width_scale: f64,
    height_scale: f64,
    stroke_width: f64,
    jitter: f64,
    rotation_deg: f64,
    digit_spacing: f64,
    opacity: u32,
    sampling_temperature: f64,
    style_bias: f64,
    trajectory_correlation: f64,
    velocity_smoothing: f64,
    pressure_variation: f64,
    baseline_wave: f64,
    ink_bleed: f64,
    ink_mottling: f64,
    dry_pen: f64,
    paper_absorption: f64,
}

#[derive(Serialize)]
struct FogData {
    items: BTreeMap<String, BTreeMap<String, FogCell>>,
    totals: BTreeMap<String, u32>,
    max_score: u32,
}

#[derive(Serialize)]
struct FogCell {
    score: u32,
    mark: String,
}

#[derive(Serialize)]
struct MdsData {
    part_ia: BTreeMap<String, u32>,
    part_i: BTreeMap<String, u32>,
    part_ii: BTreeMap<String, u32>,
    part_iii: BTreeMap<String, BTreeMap<String, u32>>,
    totals: BTreeMap<String, u32>,
    medication_taken: bool,
    clinical_status_off: bool,
    clinical_status_on: bool,
    levodopa_taken: bool,
    dyskinesia_on_a: bool,
    dyskinesia_on_b: bool,
}

#[derive(Serialize)]
struct MdsPartIvData {
    items: BTreeMap<String, u32>,
    total: u32,
    waking_hours: u32,
    dyskinesia_hours: u32,
    dyskinesia_percent: u32,
    off_hours: u32,
    off_percent: u32,
    dystonia_hours: u32,
    dystonia_percent_of_off: u32,
}

#[derive(Serialize)]
struct Page2SummaryData {
    bdi_ii: u32,
    fog_q: u32,
    nms: u32,
    ipq_icd: u32,
    ipq: u32,
    lars: u32,
    mfis: u32,
    pdss: u32,
    pdq39: BTreeMap<String, String>,
    berg_balance: BTreeMap<String, u32>,
    fog_ziegler: BTreeMap<String, u32>,
    gait_rite_done: BTreeMap<String, bool>,
    gait_rite: BTreeMap<String, GaitRiteConditionData>,
    schwab_england: BTreeMap<String, u32>,
}

#[derive(Serialize)]
struct GaitRiteConditionData {
    walk_1_seconds: String,
    walk_1_steps: u32,
    walk_1_freezing: u32,
    walk_2_seconds: String,
    walk_2_steps: u32,
    walk_2_freezing: u32,
    mean_seconds: String,
    mean_steps: String,
    mean_freezing: u32,
}

fn main() {
    let case_count = env::var("FHIR_CASE_COUNT")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(CASE_COUNT);
    let cases = generate_cases(case_count);
    let template_set = TemplateSet::from_env();
    let output_root = PathBuf::from(OUTPUT_ROOT);
    let generated_at_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before Unix epoch")
        .as_secs();
    let run_id = env::var("FHIR_RUN_ID").unwrap_or_else(|_| format!("run-{generated_at_unix}"));
    let out_dir = output_root.join("runs").join(&run_id);
    if out_dir.exists() {
        panic!(
            "run directory already exists; choose a unique FHIR_RUN_ID: {}",
            out_dir.display()
        );
    }
    fs::create_dir_all(&out_dir).expect("failed to create run output directory");

    let manifest_path = out_dir.join("rust_manifest_input.json");
    let json = serde_json::to_string_pretty(&cases).expect("failed to serialize cases");
    fs::write(&manifest_path, json).expect("failed to write Rust manifest");

    render_cases_rust(&cases, &out_dir, template_set).expect("failed to render PDFs in Rust");

    write_fhir_responses(&cases, &out_dir.join("fhir_responses"))
        .expect("failed to write Rust FHIR QuestionnaireResponse files");

    write_quality_control_reports(&cases, &out_dir, template_set)
        .expect("failed to write Rust quality-control reports");

    let latest_run = json!({
        "run_id": run_id,
        "generated_at_unix": generated_at_unix,
        "case_count": cases.len(),
        "run_dir": out_dir,
        "template_set": template_set.as_str(),
        "manifest": out_dir.join("id_date_manifest.json"),
        "quality_control_report": out_dir.join("quality_control_report.json"),
        "quality_control_summary": out_dir.join("quality_control_summary.md"),
    });
    fs::create_dir_all(&output_root).expect("failed to create output root");
    fs::write(
        output_root.join("latest_run.json"),
        serde_json::to_string_pretty(&latest_run).expect("failed to serialize latest-run metadata"),
    )
    .expect("failed to write latest-run metadata");

    println!(
        "Rust generated case data, wrote FHIR, rendered PDFs, and validated {} cases in {}",
        cases.len(),
        out_dir.display()
    );
    println!(
        "Latest-run pointer: {}",
        output_root.join("latest_run.json").display()
    );
}

fn render_cases_rust(
    cases: &[CaseRecord],
    out_dir: &Path,
    template_set: TemplateSet,
) -> std::io::Result<()> {
    fs::create_dir_all(out_dir)?;
    write_manifest_files(cases, out_dir)?;

    let mut audit = Vec::with_capacity(cases.len());
    for case in cases {
        let pdf_path = out_dir.join(format!(
            "use_case_{}_{}.pdf",
            case.case_number, case.case_id
        ));
        render_case_pdf_rust(case, &pdf_path, template_set)?;
        audit.push(json!({
            "case_number": case.case_number,
            "case_id": case.case_id,
            "pdf": pdf_path,
            "renderer": "rust-printpdf",
            "template_set": template_set.as_str(),
            "pages": 5,
        }));
    }

    fs::write(
        out_dir.join("pdf_render_audit.json"),
        serde_json::to_string_pretty(&audit).expect("failed to serialize PDF render audit"),
    )?;

    println!(
        "Rust rendered {} synthetic questionnaire PDFs in {}/",
        cases.len(),
        out_dir.display()
    );
    println!(
        "Manifest JSON: {}",
        out_dir.join("id_date_manifest.json").display()
    );
    println!(
        "Manifest CSV: {}",
        out_dir.join("id_date_manifest.csv").display()
    );
    println!(
        "PDF render audit: {}",
        out_dir.join("pdf_render_audit.json").display()
    );
    Ok(())
}

fn write_manifest_files(cases: &[CaseRecord], out_dir: &Path) -> std::io::Result<()> {
    let manifest_json = serde_json::to_string_pretty(cases).expect("failed to serialize manifest");
    fs::write(out_dir.join("id_date_manifest.json"), manifest_json)?;

    let mut csv = String::new();
    csv.push_str("case_number,case_id,patient_name,patient_address,patient_phone,referring_doctor,exam_date,examiner,op_date,birth_date,motilium_time,t1_time,madopar_dose_mg,madopar_time,t2_time,dbs_system,program_number,moca_score,mattis_score\n");
    for case in cases {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            case.case_number,
            case.case_id,
            case.patient_name,
            case.patient_address,
            case.patient_phone,
            case.referring_doctor,
            case.exam_date,
            case.examiner,
            case.op_date,
            case.birth_date,
            case.motilium_time,
            case.t1_time,
            case.madopar_dose_mg,
            case.madopar_time,
            case.t2_time,
            case.dbs_system,
            case.program_number,
            case.moca_score,
            case.mattis_score
        ));
    }
    fs::write(out_dir.join("id_date_manifest.csv"), csv)?;
    Ok(())
}

fn render_case_pdf_rust(
    case: &CaseRecord,
    out_path: &Path,
    template_set: TemplateSet,
) -> std::io::Result<()> {
    let (doc, page1, layer1) = PdfDocument::new(
        &format!("use_case_{}_{}", case.case_number, case.case_id),
        Mm(PAGE_WIDTH_MM),
        Mm(PAGE_HEIGHT_MM),
        "Page 1",
    );
    let font = load_handwriting_font(&doc, case);
    let printed_font = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .expect("failed to load built-in PDF font");

    for page_index in 0..5 {
        let layer = if page_index == 0 {
            doc.get_page(page1).get_layer(layer1)
        } else {
            let (page, layer) = doc.add_page(
                Mm(PAGE_WIDTH_MM),
                Mm(PAGE_HEIGHT_MM),
                &format!("Page {}", page_index + 1),
            );
            doc.get_page(page).get_layer(layer)
        };

        draw_page_background(&layer, page_index, template_set)?;
        let mut rng = StdRng::seed_from_u64(
            case.case_number.parse::<u64>().unwrap_or(1) * 10_000 + page_index as u64,
        );
        if template_set == TemplateSet::Prae2 {
            match page_index {
                0 => render_prae2_page_one(&layer, &font, case, &mut rng),
                1 => render_prae2_page_two(&layer, &font, &printed_font, case, &mut rng),
                2 => render_prae2_page_three(&layer, &font, case, &mut rng),
                3 => render_prae2_page_four(&layer, &font, case, &mut rng),
                4 => render_prae2_page_five(&layer, &font, case, &mut rng),
                _ => {}
            }
        } else {
            match page_index {
                0 => render_page_one(&layer, &font, case, &mut rng),
                1 => render_page_two(&layer, &font, case, &mut rng),
                2 => render_page_three(&layer, &font, case, &mut rng),
                3 => render_page_four(&layer, &font, case, &mut rng),
                4 => render_page_five(&layer, &font, case, &mut rng),
                _ => {}
            }
        }
    }

    let mut writer = BufWriter::new(File::create(out_path)?);
    doc.save(&mut writer)
        .expect("failed to save Rust-rendered PDF");
    writer.flush()?;
    Ok(())
}

fn draw_page_background(
    layer: &PdfLayerReference,
    page_index: usize,
    template_set: TemplateSet,
) -> std::io::Result<()> {
    draw_image_page_background(layer, page_index, template_set)?;
    Ok(())
}

fn draw_image_page_background(
    layer: &PdfLayerReference,
    page_index: usize,
    template_set: TemplateSet,
) -> std::io::Result<()> {
    let preview_path = match template_set {
        TemplateSet::Prae2 => {
            if page_index == 2 {
                PathBuf::from("rendered_forms/mds_reference_previews/template_page_3.png")
            } else {
                let cleaned =
                    Path::new(PRAE2_PAGE_PREVIEW_DIR).join(format!("page_{}.png", page_index + 1));
                if cleaned.exists() {
                    cleaned
                } else {
                    PathBuf::from(format!(
                        "rendered_forms/prae2_reference_previews/template_page_{}.png",
                        page_index + 1
                    ))
                }
            }
        }
        TemplateSet::Standard => {
            if page_index == 0 {
                PathBuf::from("rendered_forms/mds_reference_previews/template_page_1.png")
            } else if page_index == 1 {
                PathBuf::from("rendered_forms/mds_reference_previews/template_page_2.png")
            } else if page_index == 2 {
                PathBuf::from("rendered_forms/mds_reference_previews/template_page_3.png")
            } else if page_index == 3 {
                PathBuf::from("rendered_forms/mds_reference_previews/template_page_4.png")
            } else if page_index == 4 {
                PathBuf::from("rendered_forms/mds_reference_previews/template_page_5.png")
            } else {
                Path::new(PAGE_PREVIEW_DIR).join(format!("page_{}.png", page_index + 1))
            }
        }
    };
    let decoded = ImageReader::open(&preview_path)
        .map_err(std::io::Error::other)?
        .decode()
        .map_err(std::io::Error::other)?;
    let rgb = decoded.to_rgb8();
    let mut jpeg_data = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg_data, 92)
        .encode(&rgb, rgb.width(), rgb.height(), ColorType::Rgb8)
        .map_err(std::io::Error::other)?;
    let image_width_px = rgb.width() as f32;
    let image_height_px = rgb.height() as f32;
    let image = Image::from(ImageXObject {
        width: Px(rgb.width() as usize),
        height: Px(rgb.height() as usize),
        color_space: ColorSpace::Rgb,
        bits_per_component: ColorBits::Bit8,
        interpolate: true,
        image_data: jpeg_data,
        image_filter: Some(ImageFilter::DCT),
        clipping_bbox: None,
    });

    image.add_to_layer(
        layer.clone(),
        ImageTransform {
            translate_x: Some(Mm(0.0)),
            translate_y: Some(Mm(0.0)),
            scale_x: Some(PAGE_WIDTH_PT as f32 / image_width_px),
            scale_y: Some(PAGE_HEIGHT_PT as f32 / image_height_px),
            dpi: Some(72.0),
            ..Default::default()
        },
    );
    Ok(())
}

fn load_handwriting_font(doc: &PdfDocumentReference, case: &CaseRecord) -> IndirectFontRef {
    for path in handwriting_font_candidates(case) {
        if let Ok(file) = File::open(path) {
            if let Ok(font) = doc.add_external_font(file) {
                return font;
            }
        }
    }
    doc.add_builtin_font(BuiltinFont::HelveticaOblique)
        .expect("failed to add fallback font")
}

fn handwriting_font_candidates(case: &CaseRecord) -> Vec<&'static str> {
    let fonts = [
        "assets/handwriting/writer_01/style.ttf",
        "assets/handwriting/writer_02/style.ttf",
        "/Users/monikam/Downloads/caveat-main/fonts/ttf/Caveat-Regular.ttf",
        "/Users/monikam/Downloads/Camiro.ttf",
        "/System/Library/Fonts/Noteworthy.ttc",
        "/System/Library/Fonts/Supplemental/Bradley Hand Bold.ttf",
        "/System/Library/Fonts/Supplemental/Apple Chancery.ttf",
        "/System/Library/Fonts/Supplemental/SignPainter.ttc",
        "/System/Library/Fonts/Supplemental/Chalkboard.ttc",
        "/System/Library/Fonts/Supplemental/ChalkboardSE.ttc",
    ];
    let primary = case
        .handwriting_font
        .parse::<usize>()
        .or_else(|_| case.handwriting_profile.parse::<usize>())
        .unwrap_or(0)
        % fonts.len();
    let mut ordered = Vec::with_capacity(fonts.len());
    ordered.push(fonts[primary]);
    for offset in 1..fonts.len() {
        ordered.push(fonts[(primary + offset) % fonts.len()]);
    }
    ordered
}

fn render_page_one(
    layer: &PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    draw_value(layer, font, &case.case_id, 430.0, 55.0, 15.0, case, rng);
    // Keep the date glyphs above the printed rule, including baseline variation.
    draw_value(layer, font, &case.exam_date, 430.0, 82.0, 15.0, case, rng);
    draw_value(layer, font, &case.examiner, 430.0, 121.0, 12.5, case, rng);
    draw_value(layer, font, &case.op_date, 205.0, 243.0, 15.0, case, rng);
    draw_value(layer, font, &case.birth_date, 205.0, 279.0, 15.0, case, rng);
    draw_value(
        layer,
        font,
        &case.motilium_time,
        493.0,
        139.0,
        14.0,
        case,
        rng,
    );
    draw_value(layer, font, &case.t1_time, 430.0, 163.0, 14.0, case, rng);
    draw_value(
        layer,
        font,
        &case.madopar_dose_mg,
        420.0,
        214.0,
        14.0,
        case,
        rng,
    );
    draw_value(
        layer,
        font,
        &case.madopar_time,
        480.0,
        214.0,
        14.0,
        case,
        rng,
    );
    draw_value(layer, font, &case.t2_time, 430.0, 240.0, 14.0, case, rng);

    for (enabled, x, y) in [
        (&case.motor_scores_done, 474.0, 367.0),
        (&case.moca_done, 474.0, 505.0),
        (&case.mattis_done, 474.0, 525.0),
        (&case.patient_questionnaires_done, 474.0, 557.0),
        (&case.medication_plan_done, 474.0, 760.0),
    ] {
        if bool_from_string(enabled) {
            draw_check(layer, x, y, case, rng);
        }
    }
}

fn render_prae2_page_one(
    layer: &PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    draw_value(layer, font, &case.case_id, 425.0, 96.0, 14.0, case, rng);
    draw_line_safe_date(layer, font, &case.exam_date, 258.0, 185.2, 10.8, case, rng);
    draw_line_safe_text(
        layer,
        font,
        &case.patient_name,
        259.0,
        219.4,
        10.0,
        case,
        rng,
    );
    draw_line_safe_date(layer, font, &case.birth_date, 259.0, 242.9, 10.2, case, rng);
    draw_line_safe_text(
        layer,
        font,
        &case.patient_address,
        259.0,
        266.8,
        8.4,
        case,
        rng,
    );
    draw_line_safe_text(
        layer,
        font,
        &case.patient_phone,
        259.0,
        288.8,
        9.1,
        case,
        rng,
    );
    draw_line_safe_text(
        layer,
        font,
        &case.referring_doctor,
        259.0,
        312.8,
        8.4,
        case,
        rng,
    );

    for (enabled, y) in [
        (&case.motor_scores_done, 390.0),
        (&case.moca_done, 552.0),
        (&case.mattis_done, 530.0),
        (&case.patient_questionnaires_done, 622.0),
    ] {
        if bool_from_string(enabled) {
            draw_prae2_completion_check(layer, 475.0, y, case, rng);
        }
    }
}

fn render_page_two(
    layer: &PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    draw_value(layer, font, &case.case_id, 370.0, 45.0, 16.0, case, rng);
    draw_value(layer, font, &case.exam_date, 370.0, 68.0, 16.0, case, rng);
    if bool_from_string(&case.circle_stn) {
        draw_ellipse(layer, 91.0, 151.0, 30.0, 17.0, case);
        draw_ellipse(layer, 91.0, 170.0, 30.0, 17.0, case);
    }
    if bool_from_string(&case.circle_prae_op) {
        draw_ellipse(layer, 360.0, 115.0, 50.0, 22.0, case);
    }

    for (value, x, y, size) in [
        (&case.dbs_system, 230.0, 106.0, 14.0),
        (&case.program_number, 140.0, 130.0, 14.0),
        (&case.left_polarity, 204.0, 151.0, 11.0),
        (&case.right_polarity, 204.0, 170.0, 11.0),
        (&case.left_contact, 238.0, 150.0, 13.0),
        (&case.right_contact, 238.0, 169.0, 13.0),
        (&case.left_pulse_width_us, 406.0, 151.0, 11.2),
        (&case.right_pulse_width_us, 406.0, 170.0, 11.2),
        (&case.left_frequency_hz, 466.0, 151.0, 10.0),
        (&case.right_frequency_hz, 466.0, 170.0, 10.0),
        (&case.left_amplitude_ma, 508.0, 151.0, 11.2),
        (&case.right_amplitude_ma, 508.0, 170.0, 11.2),
        (&case.moca_score, 190.0, 230.0, 16.0),
        (&case.mattis_score, 190.0, 255.0, 16.0),
    ] {
        draw_value(layer, font, value, x, y, size, case, rng);
    }

    render_page_two_summary(layer, font, case, rng);
}

fn render_prae2_page_two(
    layer: &PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    printed_font: &printpdf::IndirectFontRef,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    let summary = &case.page2_summary;
    cover_prae2_page_two_old_answers(layer, printed_font);
    cover_prae2_page_two_header_answers(layer);
    draw_prae2_page_two_table_labels(layer, printed_font);
    draw_prae2_table_value(layer, font, &case.case_id, 250.0, 101.8, 11.6, case, rng);
    draw_line_safe_text(
        layer,
        font,
        &case.patient_name,
        200.5,
        124.1,
        11.5,
        case,
        rng,
    );
    draw_line_safe_date(layer, font, &case.exam_date, 199.0, 159.1, 13.5, case, rng);

    for (value, x, y, size) in [
        (summary.bdi_ii.to_string(), 234.5, 247.6, 17.2),
        (summary.ipq_icd.to_string(), 234.5, 274.0, 16.0),
        (summary.ipq.to_string(), 234.5, 292.5, 16.0),
        (case.mattis_score.clone(), 224.5, 320.4, 16.8),
        (case.moca_score.clone(), 224.5, 351.0, 16.4),
        (summary.fog_q.to_string(), 224.5, 386.0, 16.0),
        (summary.nms.to_string(), 222.5, 491.0, 15.3),
    ] {
        draw_prae2_table_value(layer, font, &value, x, y, size, case, rng);
    }

    for (label, x, y, size) in [
        ("/84", 259.0, 250.0, 8.8),
        ("ICD", 198.0, 277.0, 8.6),
        ("/64", 259.0, 277.0, 8.4),
        ("IPQ", 198.0, 295.5, 8.6),
        ("/112", 259.0, 295.5, 8.4),
        ("/144", 259.0, 323.0, 8.6),
        ("/30", 259.0, 354.0, 8.6),
        ("/64", 259.0, 389.0, 8.6),
    ] {
        draw_printed_label(layer, printed_font, label, x, y, size);
    }

    for (key, x) in [
        ("si", 204.0),
        ("mobi", 246.0),
        ("adl", 288.0),
        ("ew", 330.0),
        ("stig", 371.0),
        ("su", 414.0),
        ("kog", 455.0),
        ("kom", 497.0),
        ("ku", 539.0),
    ] {
        let pct = format!("{}%", summary.pdq39[key]);
        draw_prae2_table_value(layer, font, &pct, x, 436.8, 10.1, case, rng);
    }

    for (condition, x, check_x) in [
        ("stim_on_med_off", 233.0, 230.0),
        ("stim_on_med_on", 322.0, 319.0),
    ] {
        if summary.gait_rite_done[condition] {
            draw_prae2_small_check(layer, check_x, 649.8, case, rng);
        }
        draw_prae2_table_value(
            layer,
            font,
            &summary.berg_balance[condition].to_string(),
            x,
            554.4,
            16.4,
            case,
            rng,
        );
        draw_printed_label(layer, printed_font, "/28", x + 20.0, 559.5, 8.0);

        draw_prae2_table_value(
            layer,
            font,
            &summary.fog_ziegler[condition].to_string(),
            x,
            597.8,
            16.1,
            case,
            rng,
        );
        draw_printed_label(layer, printed_font, "/36", x + 20.0, 603.0, 8.0);

        let gait = &summary.gait_rite[condition];
        for (value, dx, y, size) in [
            (gait.walk_1_seconds.clone(), -35.0, 654.0, 13.9),
            (gait.walk_1_steps.to_string(), -35.0, 668.2, 13.7),
            (gait.walk_1_freezing.to_string(), -35.0, 682.0, 13.5),
        ] {
            if !value.is_empty() {
                draw_prae2_table_value(layer, font, &value, x + dx, y, size, case, rng);
            }
        }
        draw_printed_label(layer, printed_font, "s", x + 24.0, 657.9, 6.8);
        draw_printed_label(layer, printed_font, "Schritte", x + 24.0, 672.0, 6.8);
        draw_printed_label(layer, printed_font, "Freezing", x + 24.0, 685.7, 6.8);

        draw_prae2_table_value(
            layer,
            font,
            &summary.schwab_england[condition].to_string(),
            x,
            701.0,
            17.0,
            case,
            rng,
        );
        draw_printed_label(layer, printed_font, "%", x + 23.0, 705.2, 8.0);
    }
}

fn cover_prae2_page_two_old_answers(_layer: &PdfLayerReference, _printed_font: &IndirectFontRef) {
    // Old answers are removed during template preparation. Runtime white patches made
    // the page look pasted and erased restored scan lines, so rendering stays overlay-only.
}

fn draw_prae2_page_two_table_labels(layer: &PdfLayerReference, printed_font: &IndirectFontRef) {
    for (label, x) in [
        ("SI", 203.0),
        ("Mobi", 241.0),
        ("ADL", 285.0),
        ("EW", 329.0),
        ("Stig.", 366.0),
        ("SU", 413.0),
        ("Kog.", 451.0),
        ("Kom.", 491.0),
        ("KU", 535.0),
    ] {
        draw_printed_label(layer, printed_font, label, x, 425.0, 9.0);
    }

    draw_printed_label(layer, printed_font, "Med OFF", 207.0, 542.0, 9.0);
    draw_printed_label(layer, printed_font, "Med ON", 296.0, 542.0, 9.0);
}

fn cover_prae2_page_two_header_answers(layer: &PdfLayerReference) {
    draw_white_rect(layer, 244.0, 90.8, 102.0, 18.5);
    draw_white_rect(layer, 154.0, 115.0, 188.0, 24.0);
    draw_white_rect(layer, 154.0, 150.0, 188.0, 25.0);
    draw_form_line(layer, 176.0, 132.8, 330.0, 132.8, 0.43);
    draw_form_line(layer, 176.0, 169.7, 330.0, 169.7, 0.45);
}

fn draw_printed_label(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    value: &str,
    x_pt: f64,
    y_pt: f64,
    font_size: f64,
) {
    layer.set_fill_color(Color::Rgb(Rgb::new(0.02, 0.02, 0.02, None)));
    layer.use_text(
        value,
        font_size as f32,
        Mm(pt_to_mm(x_pt)),
        Mm(pt_to_mm(PAGE_HEIGHT_PT - y_pt - font_size * 0.30)),
        font,
    );
}

fn draw_white_rect(layer: &PdfLayerReference, x: f64, y: f64, width: f64, height: f64) {
    layer.set_fill_color(Color::Rgb(Rgb::new(1.0, 1.0, 1.0, None)));
    let polygon = Polygon {
        rings: vec![vec![
            (
                Point::new(Mm(pt_to_mm(x)), Mm(pt_to_mm(PAGE_HEIGHT_PT - y))),
                false,
            ),
            (
                Point::new(Mm(pt_to_mm(x + width)), Mm(pt_to_mm(PAGE_HEIGHT_PT - y))),
                false,
            ),
            (
                Point::new(
                    Mm(pt_to_mm(x + width)),
                    Mm(pt_to_mm(PAGE_HEIGHT_PT - y - height)),
                ),
                false,
            ),
            (
                Point::new(Mm(pt_to_mm(x)), Mm(pt_to_mm(PAGE_HEIGHT_PT - y - height))),
                false,
            ),
        ]],
        mode: PolygonMode::Fill,
        ..Default::default()
    };
    layer.add_polygon(polygon);
}

fn draw_form_line(layer: &PdfLayerReference, x0: f64, y0: f64, x1: f64, y1: f64, thickness: f64) {
    layer.set_outline_color(Color::Rgb(Rgb::new(0.015, 0.015, 0.015, None)));
    layer.set_outline_thickness(thickness as f32);
    draw_polyline(layer, &[(x0, y0), (x1, y1)], false);
}

fn render_page_two_summary(
    layer: &PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    let summary = &case.page2_summary;
    for (value, x, y) in [
        (summary.bdi_ii.to_string(), 193.0, 279.0),
        (summary.fog_q.to_string(), 193.0, 302.0),
        (summary.nms.to_string(), 193.0, 325.0),
        (summary.ipq_icd.to_string(), 193.0, 358.0),
        (summary.ipq.to_string(), 193.0, 393.0),
        (summary.lars.to_string(), 193.0, 390.0),
        (summary.mfis.to_string(), 305.0, 390.0),
        (summary.pdss.to_string(), 430.0, 390.0),
    ] {
        draw_value(layer, font, &value, x, y, 12.5, case, rng);
    }

    for (key, x) in [
        ("si", 158.0),
        ("mobi", 204.0),
        ("adl", 251.0),
        ("ew", 295.0),
        ("stig", 337.0),
        ("su", 379.0),
        ("kog", 421.0),
        ("kom", 465.0),
        ("ku", 495.0),
    ] {
        draw_value(layer, font, &summary.pdq39[key], x, 430.0, 9.4, case, rng);
    }

    for (condition, x, check_x) in [
        ("stim_on_med_off", 176.0, 194.0),
        ("stim_on_med_on", 275.0, 293.0),
        ("stim_off_med_off", 382.0, 400.0),
        ("stim_off_med_on", 474.0, 492.0),
    ] {
        let gait_done = summary.gait_rite_done[condition];
        if gait_done {
            draw_check(layer, check_x, 563.5, case, rng);
        }
        draw_value(
            layer,
            font,
            &summary.berg_balance[condition].to_string(),
            x,
            511.0,
            12.2,
            case,
            rng,
        );
        draw_value(
            layer,
            font,
            &summary.fog_ziegler[condition].to_string(),
            x,
            535.0,
            12.2,
            case,
            rng,
        );
        draw_value(
            layer,
            font,
            &summary.schwab_england[condition].to_string(),
            x,
            757.0,
            12.0,
            case,
            rng,
        );
        if !gait_done {
            continue;
        }
        let gait = &summary.gait_rite[condition];
        for (value, y) in [
            (gait.walk_1_seconds.clone(), 612.0),
            (gait.walk_1_steps.to_string(), 625.0),
            (gait.walk_1_freezing.to_string(), 638.0),
            (gait.walk_2_seconds.clone(), 675.0),
            (gait.walk_2_steps.to_string(), 688.0),
            (gait.walk_2_freezing.to_string(), 701.0),
            (gait.mean_seconds.clone(), 717.0),
            (gait.mean_steps.clone(), 730.0),
            (gait.mean_freezing.to_string(), 743.0),
        ] {
            if value.is_empty() {
                continue;
            }
            draw_value(layer, font, &value, x - 15.0, y + 1.0, 7.4, case, rng);
        }
    }
}

fn render_page_three(
    layer: &PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    draw_value(layer, font, &case.case_id, 112.0, 45.0, 15.0, case, rng);
    draw_value(layer, font, &case.exam_date, 338.0, 45.0, 15.0, case, rng);
    draw_check(layer, 203.0, 151.0, case, rng);

    for (link_id, y) in [
        ("1.1", 218.0),
        ("1.2", 230.0),
        ("1.3", 241.0),
        ("1.4", 253.0),
        ("1.5", 265.0),
        ("1.6", 277.0),
    ] {
        draw_value(
            layer,
            font,
            &case.mds.part_ia[link_id].to_string(),
            223.0,
            y + 3.2,
            11.4,
            case,
            rng,
        );
    }
    for (link_id, y) in [
        ("1.7", 362.0),
        ("1.8", 374.0),
        ("1.9", 386.0),
        ("1.10", 398.0),
        ("1.11", 410.0),
        ("1.12", 422.0),
        ("1.13", 434.0),
    ] {
        draw_value(
            layer,
            font,
            &case.mds.part_i[link_id].to_string(),
            223.0,
            y + 3.2,
            11.4,
            case,
            rng,
        );
    }
    for (link_id, y) in [
        ("2.1", 491.0),
        ("2.2", 503.0),
        ("2.3", 515.0),
        ("2.4", 527.0),
        ("2.5", 539.0),
        ("2.6", 551.0),
        ("2.7", 563.0),
        ("2.8", 575.0),
        ("2.9", 587.0),
        ("2.10", 599.0),
        ("2.11", 615.0),
        ("2.12", 635.0),
        ("2.13", 648.0),
    ] {
        draw_value(
            layer,
            font,
            &case.mds.part_ii[link_id].to_string(),
            223.0,
            y + 3.2,
            11.4,
            case,
            rng,
        );
    }

    for (link_id, y) in part_iii_rows() {
        let row = &case.mds.part_iii[link_id];
        draw_value(
            layer,
            font,
            &row["a"].to_string(),
            429.0,
            y + 3.2,
            11.2,
            case,
            rng,
        );
        draw_value(
            layer,
            font,
            &row["b"].to_string(),
            462.0,
            y + 3.2,
            11.2,
            case,
            rng,
        );
    }
    for (value, x, y) in [
        (case.mds.totals["part_ia"], 219.0, 285.0),
        (case.mds.totals["part_i"], 219.0, 459.0),
        (case.mds.totals["part_ii"], 219.0, 696.0),
        (case.mds.totals["part_iii_a"], 426.0, 696.0),
        (case.mds.totals["part_iii_b"], 458.0, 696.0),
    ] {
        draw_value(layer, font, &value.to_string(), x, y, 12.8, case, rng);
    }

    draw_check(layer, 203.0, 319.0, case, rng);
    if case.mds.medication_taken {
        draw_check(layer, 246.0, 706.0, case, rng);
    }
    if case.mds.clinical_status_off {
        draw_check(layer, 205.0, 726.0, case, rng);
    } else if case.mds.clinical_status_on {
        draw_check(layer, 246.0, 726.0, case, rng);
    }
    if case.mds.levodopa_taken {
        draw_check(layer, 246.0, 748.0, case, rng);
    }
    if case.mds.dyskinesia_on_a {
        draw_check(layer, 424.0, 737.0, case, rng);
    } else {
        draw_check(layer, 424.0, 725.0, case, rng);
    }
    if case.mds.dyskinesia_on_b {
        draw_check(layer, 461.0, 737.0, case, rng);
    } else {
        draw_check(layer, 461.0, 725.0, case, rng);
    }
    draw_check(layer, 424.0, 747.0, case, rng);
    draw_check(layer, 461.0, 747.0, case, rng);
}

fn render_prae2_page_three(
    layer: &PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    cover_prae2_page_three_old_answers(layer);
    render_page_three(layer, font, case, rng);
}

fn cover_prae2_page_three_old_answers(_layer: &PdfLayerReference) {
    // The prepared template already removes previous answer marks while preserving
    // detected form lines. Avoid runtime redaction so page 3 keeps the scanned grid.
}

fn render_page_four(
    layer: &PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    draw_value(layer, font, &case.case_id, 370.0, 45.0, 15.0, case, rng);
    draw_value(layer, font, &case.exam_date, 370.0, 68.0, 15.0, case, rng);
    for (link_id, x, y) in [
        ("4.1", 261.0, 153.0),
        ("4.2", 261.0, 169.0),
        ("4.3", 261.0, 189.0),
        ("4.4", 261.0, 206.0),
        ("4.5", 261.0, 228.0),
        ("4.6", 261.0, 251.0),
    ] {
        draw_value(
            layer,
            font,
            &case.mds_part_iv.items[link_id].to_string(),
            x,
            y,
            10.2,
            case,
            rng,
        );
    }
    draw_value(
        layer,
        font,
        &case.mds_part_iv.total.to_string(),
        250.0,
        270.0,
        11.0,
        case,
        rng,
    );
    for (value, x, y) in [
        (case.mds_part_iv.waking_hours, 363.0, 385.0),
        (case.mds_part_iv.dyskinesia_hours, 363.0, 403.0),
        (case.mds_part_iv.dyskinesia_percent, 363.0, 421.0),
        (case.mds_part_iv.waking_hours, 363.0, 491.0),
        (case.mds_part_iv.off_hours, 363.0, 509.0),
        (case.mds_part_iv.off_percent, 363.0, 527.0),
        (case.mds_part_iv.off_hours, 363.0, 598.0),
        (case.mds_part_iv.dystonia_hours, 363.0, 616.0),
        (case.mds_part_iv.dystonia_percent_of_off, 363.0, 634.0),
    ] {
        draw_value(layer, font, &value.to_string(), x, y, 10.2, case, rng);
    }
}

fn render_prae2_page_four(
    layer: &PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    cover_prae2_page_four_old_answers(layer);
    draw_value(layer, font, &case.case_id, 392.0, 52.0, 12.4, case, rng);
    draw_line_safe_date(layer, font, &case.exam_date, 392.0, 77.0, 11.6, case, rng);

    draw_prae2_table_value(
        layer,
        font,
        &case.mds_part_iv.total.to_string(),
        248.0,
        97.0,
        12.4,
        case,
        rng,
    );

    for (link_id, x, y) in [
        ("4.1", 265.0, 119.0),
        ("4.2", 265.0, 138.0),
        ("4.3", 265.0, 162.0),
        ("4.4", 265.0, 185.0),
        ("4.5", 265.0, 212.0),
        ("4.6", 265.0, 244.0),
    ] {
        draw_prae2_table_value(
            layer,
            font,
            &case.mds_part_iv.items[link_id].to_string(),
            x,
            y,
            12.0,
            case,
            rng,
        );
    }
}

fn cover_prae2_page_four_old_answers(layer: &PdfLayerReference) {
    for (x, y, w, h) in [
        (236.0, 84.0, 54.0, 23.0),
        (246.0, 106.0, 42.0, 22.0),
        (246.0, 125.0, 42.0, 22.0),
        (246.0, 148.0, 42.0, 24.0),
        (246.0, 171.0, 42.0, 25.0),
        (246.0, 199.0, 42.0, 25.0),
        (246.0, 231.0, 42.0, 25.0),
    ] {
        draw_white_rect(layer, x, y, w, h);
    }
}

fn render_page_five(
    layer: &PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    draw_value(layer, font, &case.case_id, 325.0, 53.0, 15.0, case, rng);
    draw_value(layer, font, &case.exam_date, 325.0, 78.0, 15.0, case, rng);
    let col_x = BTreeMap::from([("a", 399.0), ("b", 435.0), ("c", 468.0), ("d", 501.0)]);
    let row_y = BTreeMap::from([
        ("1", 209.0),
        ("2", 227.0),
        ("3", 246.0),
        ("4", 265.0),
        ("5", 305.0),
        ("6", 323.0),
        ("7", 342.0),
        ("8", 361.0),
        ("9", 400.0),
        ("10", 419.0),
        ("11", 439.0),
        ("12", 458.0),
    ]);
    for (row, cols) in &case.fog.items {
        for (col, cell) in cols {
            let mark = cell.score.to_string();
            draw_value(
                layer,
                font,
                &mark,
                col_x[col.as_str()],
                row_y[row.as_str()],
                10.5,
                case,
                rng,
            );
        }
    }
    for (col, total) in &case.fog.totals {
        draw_value(
            layer,
            font,
            &total.to_string(),
            col_x[col.as_str()],
            478.0,
            10.5,
            case,
            rng,
        );
    }
}

fn render_prae2_page_five(
    layer: &PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    draw_value(layer, font, &case.case_id, 250.0, 79.0, 12.5, case, rng);
    draw_value(layer, font, &case.exam_date, 455.0, 79.0, 12.5, case, rng);

    let columns = [
        ("stim_on_med_off", "a", 455.0),
        ("stim_on_med_on", "b", 488.0),
    ];
    let row_y = BTreeMap::from([
        ("1", 207.0),
        ("2", 222.0),
        ("3", 237.0),
        ("4", 252.0),
        ("5", 281.0),
        ("6", 297.0),
        ("7", 312.0),
        ("8", 327.0),
        ("9", 358.0),
        ("10", 373.0),
        ("11", 388.0),
        ("12", 403.0),
    ]);

    for (_, col, x) in columns {
        for row in 1..=12 {
            let row_key = row.to_string();
            if let Some(cell) = case
                .fog
                .items
                .get(&row_key)
                .and_then(|row_data| row_data.get(col))
            {
                draw_value(
                    layer,
                    font,
                    &cell.score.to_string(),
                    x,
                    row_y[row_key.as_str()],
                    11.8,
                    case,
                    rng,
                );
            }
        }
        if let Some(total) = case.fog.totals.get(col) {
            draw_value(layer, font, &total.to_string(), x, 468.0, 12.2, case, rng);
        }
    }
}

fn part_iii_rows() -> Vec<(&'static str, f64)> {
    vec![
        ("3.1", 218.0),
        ("3.2", 230.0),
        ("3.3a", 242.0),
        ("3.3b", 254.0),
        ("3.3c", 266.0),
        ("3.3d", 278.0),
        ("3.3e", 290.0),
        ("3.4a", 312.0),
        ("3.4b", 324.0),
        ("3.5a", 336.0),
        ("3.5b", 348.0),
        ("3.6a", 371.0),
        ("3.6b", 383.0),
        ("3.7a", 406.0),
        ("3.7b", 418.0),
        ("3.8a", 441.0),
        ("3.8b", 453.0),
        ("3.9", 465.0),
        ("3.10", 477.0),
        ("3.11", 489.0),
        ("3.12", 501.0),
        ("3.13", 513.0),
        ("3.14", 525.0),
        ("3.15a", 537.0),
        ("3.15b", 549.0),
        ("3.16a", 561.0),
        ("3.16b", 573.0),
        ("3.17a", 585.0),
        ("3.17b", 597.0),
        ("3.17c", 609.0),
        ("3.17d", 621.0),
        ("3.17e", 633.0),
        ("3.18", 653.0),
    ]
}

fn draw_value(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    value: &str,
    x_pt: f64,
    y_pt: f64,
    font_size: f64,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    if value.is_empty() || value == "-" {
        return;
    }
    let x = x_pt + rng.gen_range(-0.9..=0.9);
    let base_y = y_pt + rng.gen_range(-0.45..=0.75);
    let size_scale = case
        .handwriting_size_scale
        .parse::<f64>()
        .unwrap_or(1.0)
        .clamp(0.80, 1.00);
    let height_scale = case.stroke_style.height_scale.clamp(0.88, 1.04);
    let max_size = (font_size * 1.035).max(8.2);
    let effective_size = (font_size * size_scale * height_scale * 1.01).clamp(8.2, max_size);
    let (r, g, b) = pen_rgb(case);
    layer.set_fill_color(Color::Rgb(Rgb::new(r, g, b, None)));
    if should_draw_as_sequence(value) {
        draw_value_sequence(layer, font, value, x, base_y, effective_size, case, rng);
    } else {
        layer.use_text(
            value,
            effective_size as f32,
            Mm(pt_to_mm(x)),
            Mm(pt_to_mm(PAGE_HEIGHT_PT - base_y - effective_size * 0.54)),
            font,
        );
    }
}

fn should_draw_as_sequence(value: &str) -> bool {
    value.len() > 1
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | ',' | ':' | '-' | '+' | '/'))
}

fn draw_value_sequence(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    value: &str,
    x_pt: f64,
    y_pt: f64,
    font_size: f64,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    let mut cursor_x = x_pt;
    let mut baseline = y_pt;
    let writer_mode = handwriting_visual_mode(case);
    let width_scale = case.stroke_style.width_scale.clamp(0.84, 1.12) * writer_mode.width;
    let spacing = case.stroke_style.digit_spacing.clamp(0.02, 0.12) * writer_mode.spacing;
    let jitter = case.stroke_style.jitter.clamp(0.010, 0.034) * writer_mode.jitter;
    let wave = case.stroke_style.baseline_wave.clamp(0.12, 0.76) * writer_mode.wave;
    for (idx, ch) in value.chars().enumerate() {
        let phase = idx as f64 * 0.82 + case.stroke_style.style_bias;
        let char_x = cursor_x
            + rng.gen_range(-0.22..=0.24) * writer_mode.x_jitter
            + phase.sin() * jitter * 3.0;
        let char_y = baseline
            + rng.gen_range(-0.30..=0.34) * writer_mode.y_jitter
            + phase.cos() * wave * 0.28;
        let char_size = font_size
            * rng.gen_range(
                1.0 - case.stroke_style.pressure_variation * writer_mode.pressure_down
                    ..=1.0 + case.stroke_style.pressure_variation * writer_mode.pressure_up,
            );
        layer.use_text(
            ch.to_string(),
            char_size as f32,
            Mm(pt_to_mm(char_x)),
            Mm(pt_to_mm(PAGE_HEIGHT_PT - char_y - char_size * 0.54)),
            font,
        );
        if ch == '1' && rng.gen_bool(0.22) {
            layer.use_text(
                ch.to_string(),
                (char_size * 0.98) as f32,
                Mm(pt_to_mm(char_x + rng.gen_range(0.08..=0.16))),
                Mm(pt_to_mm(PAGE_HEIGHT_PT - char_y - char_size * 0.54)),
                font,
            );
        }
        cursor_x += font_size * char_advance(ch) * width_scale + spacing * 3.0;
        baseline += rng.gen_range(-0.025..=0.025);
    }
}

fn draw_prae2_table_value(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    value: &str,
    x_pt: f64,
    y_pt: f64,
    font_size: f64,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    if value.is_empty() || value == "-" {
        return;
    }

    let (r, g, b) = pen_rgb(case);
    layer.set_fill_color(Color::Rgb(Rgb::new(r, g, b, None)));

    let writer_mode = handwriting_visual_mode(case);
    let size = (font_size
        * case
            .handwriting_size_scale
            .parse::<f64>()
            .unwrap_or(1.0)
            .clamp(0.98, 1.20)
        * rng.gen_range(1.075..=1.145))
    .max(8.4);
    let mut cursor_x = x_pt + rng.gen_range(-0.25..=0.28);
    let baseline = y_pt + rng.gen_range(-0.16..=0.18);
    let width_scale = case.stroke_style.width_scale.clamp(0.86, 1.06) * writer_mode.width;
    let spacing = case.stroke_style.digit_spacing.clamp(0.015, 0.07) * writer_mode.spacing;

    for (idx, ch) in value.chars().enumerate() {
        let phase = idx as f64 * 0.68 + case.stroke_style.style_bias;
        let char_size = size * rng.gen_range(0.990..=1.035);
        let char_x = cursor_x + rng.gen_range(-0.08..=0.10) + phase.sin() * 0.035;
        let char_y = baseline + rng.gen_range(-0.055..=0.065) + phase.cos() * 0.035;
        layer.use_text(
            ch.to_string(),
            char_size as f32,
            Mm(pt_to_mm(char_x)),
            Mm(pt_to_mm(PAGE_HEIGHT_PT - char_y - char_size * 0.34)),
            font,
        );
        cursor_x += font_size * char_advance(ch) * width_scale + spacing * 2.1;
    }
}

fn draw_line_safe_date(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    value: &str,
    x_pt: f64,
    y_pt: f64,
    font_size: f64,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    if value.is_empty() || value == "-" {
        return;
    }
    let (r, g, b) = pen_rgb(case);
    layer.set_fill_color(Color::Rgb(Rgb::new(r, g, b, None)));

    let writer_mode = handwriting_visual_mode(case);
    let mut cursor_x = x_pt + rng.gen_range(-0.35..=0.35);
    let baseline = y_pt + rng.gen_range(-0.10..=0.12);
    let width_scale = case.stroke_style.width_scale.clamp(0.88, 1.06) * writer_mode.width;
    let spacing = case.stroke_style.digit_spacing.clamp(0.02, 0.08) * writer_mode.spacing;

    for (idx, ch) in value.chars().enumerate() {
        let phase = idx as f64 * 0.72 + case.stroke_style.style_bias;
        let char_x = cursor_x + rng.gen_range(-0.10..=0.12) + phase.sin() * 0.04;
        let char_y = baseline + rng.gen_range(-0.05..=0.06) + phase.cos() * 0.03;
        let char_size = font_size * rng.gen_range(0.985..=1.025);
        layer.use_text(
            ch.to_string(),
            char_size as f32,
            Mm(pt_to_mm(char_x)),
            Mm(pt_to_mm(PAGE_HEIGHT_PT - char_y - char_size * 0.04)),
            font,
        );
        cursor_x += font_size * char_advance(ch) * width_scale + spacing * 2.4;
    }
}

fn draw_line_safe_text(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    value: &str,
    x_pt: f64,
    y_pt: f64,
    font_size: f64,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    if value.is_empty() || value == "-" {
        return;
    }
    let (r, g, b) = pen_rgb(case);
    layer.set_fill_color(Color::Rgb(Rgb::new(r, g, b, None)));

    let writer_mode = handwriting_visual_mode(case);
    let size = font_size
        * case
            .handwriting_size_scale
            .parse::<f64>()
            .unwrap_or(1.0)
            .clamp(0.88, 1.02)
        * rng.gen_range(0.98..=1.04);
    let x = x_pt + rng.gen_range(-0.35..=0.45);
    let y = y_pt + rng.gen_range(-0.12..=0.14);
    let max_chars = if size < 9.0 { 38 } else { 30 };
    let rendered = truncate_for_line(value, max_chars);

    layer.use_text(
        rendered,
        size as f32,
        Mm(pt_to_mm(x + writer_mode.x_jitter * 0.12)),
        Mm(pt_to_mm(PAGE_HEIGHT_PT - y - size * 0.06)),
        font,
    );
}

fn truncate_for_line(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    value.chars().take(max_chars).collect()
}

#[derive(Clone, Copy)]
struct HandwritingVisualMode {
    width: f64,
    spacing: f64,
    jitter: f64,
    wave: f64,
    x_jitter: f64,
    y_jitter: f64,
    pressure_down: f64,
    pressure_up: f64,
}

fn handwriting_visual_mode(case: &CaseRecord) -> HandwritingVisualMode {
    match case.handwriting_profile.parse::<usize>().unwrap_or(0) % 6 {
        // Compact clinical-note rhythm: small, fast, slightly compressed.
        0 => HandwritingVisualMode {
            width: 0.96,
            spacing: 0.88,
            jitter: 1.05,
            wave: 0.90,
            x_jitter: 0.82,
            y_jitter: 0.80,
            pressure_down: 0.12,
            pressure_up: 0.08,
        },
        // Loose, open writing like the larger handwritten samples.
        1 => HandwritingVisualMode {
            width: 1.04,
            spacing: 1.08,
            jitter: 1.14,
            wave: 1.12,
            x_jitter: 1.08,
            y_jitter: 1.06,
            pressure_down: 0.16,
            pressure_up: 0.11,
        },
        // Tall/light writing: more vertical movement but still readable in boxes.
        2 => HandwritingVisualMode {
            width: 1.02,
            spacing: 1.04,
            jitter: 1.04,
            wave: 1.34,
            x_jitter: 0.90,
            y_jitter: 1.26,
            pressure_down: 0.10,
            pressure_up: 0.07,
        },
        // Quick medical annotation: compact, darker, slightly uneven.
        3 => HandwritingVisualMode {
            width: 0.94,
            spacing: 0.90,
            jitter: 1.22,
            wave: 0.82,
            x_jitter: 1.14,
            y_jitter: 0.78,
            pressure_down: 0.18,
            pressure_up: 0.13,
        },
        // Neat form-filling style: balanced and stable.
        4 => HandwritingVisualMode {
            width: 1.00,
            spacing: 0.98,
            jitter: 0.92,
            wave: 0.76,
            x_jitter: 0.74,
            y_jitter: 0.70,
            pressure_down: 0.09,
            pressure_up: 0.06,
        },
        // Rounded, slow writer: wider digits and softer baseline drift.
        _ => HandwritingVisualMode {
            width: 1.03,
            spacing: 1.05,
            jitter: 0.98,
            wave: 1.02,
            x_jitter: 0.98,
            y_jitter: 0.96,
            pressure_down: 0.11,
            pressure_up: 0.08,
        },
    }
}

fn char_advance(ch: char) -> f64 {
    match ch {
        'i' | 'l' | '.' | ',' | ':' => 0.30,
        '1' => 0.38,
        '-' | '+' | '/' => 0.34,
        '0'..='9' => 0.52,
        'A'..='Z' => 0.58,
        _ => 0.50,
    }
}

fn draw_check(
    layer: &PdfLayerReference,
    x_pt: f64,
    y_pt: f64,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    let (r, g, b) = pen_rgb(case);
    layer.set_outline_color(Color::Rgb(Rgb::new(r, g, b, None)));
    let writer = case.handwriting_profile.parse::<usize>().unwrap_or(0);
    let thickness = match writer % 4 {
        0 => 0.54,
        1 => 0.62,
        2 => 0.48,
        _ => 0.58,
    } * case.stroke_style.stroke_width.clamp(0.82, 1.08);
    layer.set_outline_thickness(thickness as f32);

    let x = x_pt + rng.gen_range(-0.75..=0.75);
    let y = y_pt + rng.gen_range(-0.75..=0.75);
    let shape = writer % 5;
    let scale = rng.gen_range(0.84..=1.00);
    let rise = rng.gen_range(-0.45..=0.45);
    let lean = rng.gen_range(-0.45..=0.55);
    let p0 = match shape {
        0 => (x - 3.0 * scale, y + 0.7 * scale + rise),
        1 => (x - 2.2 * scale, y + 1.4 * scale + rise),
        2 => (x - 3.4 * scale, y - 0.1 * scale + rise),
        3 => (x - 2.6 * scale, y + 0.9 * scale + rise),
        _ => (x - 3.1 * scale, y + 1.1 * scale + rise),
    };
    let p1 = match shape {
        0 => (x - 0.7 * scale, y + 4.1 * scale + rise),
        1 => (x + 0.1 * scale, y + 4.8 * scale + rise),
        2 => (x - 0.5 * scale, y + 3.5 * scale + rise),
        3 => (x - 0.2 * scale, y + 4.5 * scale + rise),
        _ => (x + 0.3 * scale, y + 3.8 * scale + rise),
    };
    let p2 = match shape {
        0 => (x + 5.2 * scale + lean, y - 2.7 * scale + rise),
        1 => (x + 5.9 * scale + lean, y - 2.4 * scale + rise),
        2 => (x + 5.0 * scale + lean, y - 3.1 * scale + rise),
        3 => (x + 5.8 * scale + lean, y - 3.0 * scale + rise),
        _ => (x + 5.4 * scale + lean, y - 2.1 * scale + rise),
    };
    let bend = (
        (p1.0 + p2.0) / 2.0 + rng.gen_range(-0.35..=0.35),
        (p1.1 + p2.1) / 2.0 + rng.gen_range(-0.35..=0.35),
    );
    draw_polyline(layer, &[p0, p1, bend, p2], false);

    if rng.gen_bool(0.34) {
        layer.set_outline_thickness((thickness * rng.gen_range(0.42..=0.62)).max(0.28) as f32);
        let retrace_start = (
            p1.0 + rng.gen_range(-0.22..=0.22),
            p1.1 + rng.gen_range(-0.16..=0.18),
        );
        let retrace_end = (
            p2.0 + rng.gen_range(-0.40..=0.28),
            p2.1 + rng.gen_range(-0.32..=0.24),
        );
        draw_polyline(layer, &[retrace_start, retrace_end], false);
        layer.set_outline_thickness(thickness as f32);
    }
}

fn draw_prae2_completion_check(
    layer: &PdfLayerReference,
    x_pt: f64,
    y_pt: f64,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    let (r, g, b) = pen_rgb(case);
    layer.set_outline_color(Color::Rgb(Rgb::new(r, g, b, None)));

    let writer = case.handwriting_profile.parse::<usize>().unwrap_or(0);
    let thickness = match writer % 5 {
        0 => 0.48,
        1 => 0.54,
        2 => 0.44,
        3 => 0.50,
        _ => 0.58,
    } * case.stroke_style.stroke_width.clamp(0.78, 1.02);
    layer.set_outline_thickness(thickness as f32);

    let x = x_pt + rng.gen_range(-0.45..=0.45);
    let y = y_pt + rng.gen_range(-0.40..=0.40);
    let scale = rng.gen_range(0.98..=1.18);
    let lift = rng.gen_range(-0.20..=0.16);
    let lean = rng.gen_range(-0.20..=0.35);

    let p0 = (x - 3.0 * scale, y + 0.9 * scale + lift);
    let p1 = (x - 0.45 * scale, y + 3.4 * scale + lift);
    let p2 = (x + 5.2 * scale + lean, y - 3.5 * scale + lift);

    let p0a = (
        p0.0 + rng.gen_range(-0.12..=0.10),
        p0.1 + rng.gen_range(-0.08..=0.10),
    );
    let p1a = (
        p1.0 + rng.gen_range(-0.10..=0.12),
        p1.1 + rng.gen_range(-0.12..=0.12),
    );
    let p2a = (
        p2.0 + rng.gen_range(-0.18..=0.16),
        p2.1 + rng.gen_range(-0.16..=0.12),
    );

    let p0_mid = (
        (p0a.0 + p1a.0) / 2.0 + rng.gen_range(-0.18..=0.16),
        (p0a.1 + p1a.1) / 2.0 + rng.gen_range(-0.20..=0.16),
    );
    draw_polyline(layer, &[p0a, p0_mid, p1a], false);
    layer.set_outline_thickness((thickness * rng.gen_range(0.98..=1.24)) as f32);
    let p1_mid = (
        p1a.0 + (p2a.0 - p1a.0) * rng.gen_range(0.42..=0.58) + rng.gen_range(-0.20..=0.18),
        p1a.1 + (p2a.1 - p1a.1) * rng.gen_range(0.42..=0.58) + rng.gen_range(-0.16..=0.20),
    );
    draw_polyline(layer, &[p1a, p1_mid, p2a], false);

    if rng.gen_bool(0.28) {
        let tail = (
            p2a.0 + rng.gen_range(0.35..=0.90),
            p2a.1 + rng.gen_range(-0.16..=0.22),
        );
        layer.set_outline_thickness((thickness * rng.gen_range(0.55..=0.78)) as f32);
        draw_polyline(layer, &[p2a, tail], false);
    }

    if rng.gen_bool(0.55) {
        layer.set_outline_thickness((thickness * rng.gen_range(0.30..=0.48)).max(0.20) as f32);
        let retrace_start = (
            p1.0 + rng.gen_range(-0.18..=0.12),
            p1.1 + rng.gen_range(-0.14..=0.10),
        );
        let retrace_end = (
            p2.0 - rng.gen_range(0.45..=1.25),
            p2.1 + rng.gen_range(-0.12..=0.18),
        );
        draw_polyline(layer, &[retrace_start, retrace_end], false);
    }
}

fn draw_prae2_small_check(
    layer: &PdfLayerReference,
    x_pt: f64,
    y_pt: f64,
    case: &CaseRecord,
    rng: &mut StdRng,
) {
    let (r, g, b) = pen_rgb(case);
    layer.set_outline_color(Color::Rgb(Rgb::new(r, g, b, None)));

    let writer = case.handwriting_profile.parse::<usize>().unwrap_or(0);
    let thickness = match writer % 4 {
        0 => 0.38,
        1 => 0.44,
        2 => 0.34,
        _ => 0.40,
    } * case.stroke_style.stroke_width.clamp(0.80, 1.05);
    layer.set_outline_thickness(thickness as f32);

    let x = x_pt + rng.gen_range(-0.28..=0.28);
    let y = y_pt + rng.gen_range(-0.24..=0.24);
    let scale = rng.gen_range(0.92..=1.10);
    let lean = rng.gen_range(-0.10..=0.32);
    let lift = rng.gen_range(-0.12..=0.14);

    let p0 = (x - 2.7 * scale, y + 0.7 * scale + lift);
    let p1 = (x - 0.5 * scale, y + 3.2 * scale + lift);
    let p2 = (x + 5.3 * scale + lean, y - 3.2 * scale + lift);
    let p0_mid = (
        (p0.0 + p1.0) / 2.0 + rng.gen_range(-0.10..=0.10),
        (p0.1 + p1.1) / 2.0 + rng.gen_range(-0.12..=0.12),
    );
    let p1_mid = (
        (p1.0 + p2.0) / 2.0 + rng.gen_range(-0.12..=0.12),
        (p1.1 + p2.1) / 2.0 + rng.gen_range(-0.12..=0.10),
    );
    draw_polyline(layer, &[p0, p0_mid, p1, p1_mid, p2], false);
}

fn draw_ellipse(
    layer: &PdfLayerReference,
    x_pt: f64,
    y_pt: f64,
    width_pt: f64,
    height_pt: f64,
    case: &CaseRecord,
) {
    let (r, g, b) = pen_rgb(case);
    layer.set_outline_color(Color::Rgb(Rgb::new(r, g, b, None)));
    layer.set_outline_thickness(0.62);
    let center_x = x_pt + width_pt / 2.0;
    let center_y = y_pt + height_pt / 2.0;
    let mut points = Vec::new();
    for i in 0..24 {
        let theta = std::f64::consts::TAU * i as f64 / 24.0;
        points.push((
            center_x + theta.cos() * width_pt / 2.0,
            center_y + theta.sin() * height_pt / 2.0,
        ));
    }
    draw_polyline(layer, &points, true);
}

fn draw_polyline(layer: &PdfLayerReference, points: &[(f64, f64)], closed: bool) {
    let line = Line {
        points: points
            .iter()
            .map(|(x, y)| {
                (
                    Point::new(Mm(pt_to_mm(*x)), Mm(pt_to_mm(PAGE_HEIGHT_PT - *y))),
                    false,
                )
            })
            .collect(),
        is_closed: closed,
    };
    layer.add_line(line);
}

fn pen_rgb(case: &CaseRecord) -> (f32, f32, f32) {
    let alpha = (case.stroke_style.opacity as f32 / 255.0).clamp(0.72, 0.90);
    let base = if case.pen_color == "1" {
        (0.020_f32, 0.050_f32, 0.210_f32)
    } else {
        (0.025_f32, 0.022_f32, 0.020_f32)
    };
    (
        1.0 - (1.0 - base.0) * alpha,
        1.0 - (1.0 - base.1) * alpha,
        1.0 - (1.0 - base.2) * alpha,
    )
}

fn pt_to_mm(value: f64) -> f32 {
    (value * 25.4 / 72.0) as f32
}

fn write_fhir_responses(cases: &[CaseRecord], out_dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(out_dir)?;
    for case in cases {
        let response = questionnaire_response(case);
        let out_path = out_dir.join(format!(
            "use_case_{}_{}_questionnaire_response.json",
            case.case_number, case.case_id
        ));
        let mut body =
            serde_json::to_string_pretty(&response).expect("failed to serialize FHIR response");
        body.push('\n');
        fs::write(out_path, body)?;
    }
    println!(
        "Rust generated {} FHIR QuestionnaireResponse files in {}/",
        cases.len(),
        out_dir.display()
    );
    Ok(())
}

fn questionnaire_response(case: &CaseRecord) -> Value {
    let page_1 = item_with_children(
        "page-1",
        vec![
            item_value("patient-id", &case.case_id, "string"),
            item_value("patient-name", &case.patient_name, "string"),
            item_value("patient-address", &case.patient_address, "string"),
            item_value("patient-phone", &case.patient_phone, "string"),
            item_value("referring-doctor", &case.referring_doctor, "string"),
            item_value("exam-date", &fhir_date(&case.exam_date), "date"),
            item_value("examiner", &case.examiner, "string"),
            item_value("op-date", &fhir_date(&case.op_date), "date"),
            item_value("birth-date", &fhir_date(&case.birth_date), "date"),
            item_with_children(
                "medication",
                vec![
                    item_value("motilium-time", &fhir_time(&case.motilium_time), "time"),
                    item_value("t1-time", &fhir_time(&case.t1_time), "time"),
                    item_value("madopar-dose", &case.madopar_dose_mg, "integer"),
                    item_value("madopar-time", &fhir_time(&case.madopar_time), "time"),
                    item_value("t2-time", &fhir_time(&case.t2_time), "time"),
                ],
            ),
            item_with_children(
                "contents-checklist",
                vec![
                    item_value("motor-scores-done", &case.motor_scores_done, "boolean"),
                    item_value("moca-done", &case.moca_done, "boolean"),
                    item_value("mattis-done", &case.mattis_done, "boolean"),
                    item_value(
                        "patient-questionnaires-done",
                        &case.patient_questionnaires_done,
                        "boolean",
                    ),
                    item_value(
                        "medication-plan-done",
                        &case.medication_plan_done,
                        "boolean",
                    ),
                ],
            ),
        ],
    );

    let mut page_2_children = vec![
        item_value("dbs-system", &case.dbs_system, "string"),
        item_value("program-number", &case.program_number, "integer"),
        item_with_children(
            "dbs-left",
            vec![
                item_value("left-target", &target_from_case(case), "string"),
                item_value("left-polarity", &case.left_polarity, "string"),
                item_value("left-contact", &case.left_contact, "string"),
                item_value("left-pulse-width-us", &case.left_pulse_width_us, "integer"),
                item_value("left-frequency-hz", &case.left_frequency_hz, "integer"),
                item_value("left-amplitude-ma", &case.left_amplitude_ma, "decimal"),
            ],
        ),
        item_with_children(
            "dbs-right",
            vec![
                item_value("right-target", &target_from_case(case), "string"),
                item_value("right-polarity", &case.right_polarity, "string"),
                item_value("right-contact", &case.right_contact, "string"),
                item_value(
                    "right-pulse-width-us",
                    &case.right_pulse_width_us,
                    "integer",
                ),
                item_value("right-frequency-hz", &case.right_frequency_hz, "integer"),
                item_value("right-amplitude-ma", &case.right_amplitude_ma, "decimal"),
            ],
        ),
        item_value("moca", &case.moca_score, "integer"),
        item_value("mattis", &case.mattis_score, "integer"),
    ];
    page_2_children.push(page2_summary_response(&case.page2_summary));

    let response_items = vec![
        page_1,
        item_with_children("page-2", page_2_children),
        mds_page_response(&case.mds),
        mds_part_iv_response(&case.mds_part_iv),
        fog_page_response(&case.fog),
    ];

    json!({
        "resourceType": "QuestionnaireResponse",
        "id": format!("synthetic-case-{}", case.case_number),
        "questionnaire": QUESTIONNAIRE_ID,
        "status": "completed",
        "subject": {
            "type": "Patient",
            "identifier": {
                "system": "urn:synthetic:fhir-questionnaire-generator:case-id",
                "value": case.case_id,
            },
        },
        "authored": format!("{}T09:00:00+01:00", fhir_date(&case.exam_date)),
        "item": response_items,
    })
}

fn fog_page_response(fog: &FogData) -> Value {
    let mut children = Vec::new();
    for row in 1..=12 {
        let row_key = row.to_string();
        let mut row_children = Vec::new();
        if let Some(row_data) = fog.items.get(&row_key) {
            for col in ["a", "b", "c", "d"] {
                if let Some(cell) = row_data.get(col) {
                    row_children.push(item_u32(&format!("fog-{row_key}{col}"), cell.score));
                }
            }
        }
        children.push(item_with_children(&format!("fog-{row_key}"), row_children));
    }

    for col in ["a", "b", "c", "d"] {
        if let Some(total) = fog.totals.get(col) {
            children.push(item_u32(&format!("fog-total-{col}"), *total));
        }
    }

    item_with_children("page-5", children)
}

fn mds_page_response(mds: &MdsData) -> Value {
    let part_ia = mds
        .part_ia
        .iter()
        .map(|(link_id, value)| item_u32(link_id, *value))
        .collect();
    let part_i = mds
        .part_i
        .iter()
        .map(|(link_id, value)| item_u32(link_id, *value))
        .collect();
    let part_ii = mds
        .part_ii
        .iter()
        .map(|(link_id, value)| item_u32(link_id, *value))
        .collect();
    let part_iii = mds
        .part_iii
        .iter()
        .map(|(link_id, row)| {
            item_with_children(
                link_id,
                row.iter()
                    .map(|(condition, value)| item_u32(&format!("{link_id}-{condition}"), *value))
                    .collect(),
            )
        })
        .collect();

    item_with_children(
        "page-3",
        vec![
            item_with_children("mds-updrs-part-i-a", part_ia),
            item_with_children("mds-updrs-part-i-b", part_i),
            item_with_children("mds-updrs-part-ii", part_ii),
            item_with_children("mds-updrs-part-iii", part_iii),
            item_with_children(
                "mds-updrs-totals",
                vec![
                    item_u32("part-ia-total", mds.totals["part_ia"]),
                    item_u32("part-i-total", mds.totals["part_i"]),
                    item_u32("part-ii-total", mds.totals["part_ii"]),
                    item_u32("part-iii-a-total", mds.totals["part_iii_a"]),
                    item_u32("part-iii-b-total", mds.totals["part_iii_b"]),
                ],
            ),
            item_with_children(
                "checkboxes",
                vec![
                    item_bool("info-patient", true),
                    item_bool("questionnaire-patient", true),
                    item_bool("medication-yes", mds.medication_taken),
                    item_bool("clinical-off", mds.clinical_status_off),
                    item_bool(
                        "clinical-on",
                        !mds.clinical_status_off && mds.clinical_status_on,
                    ),
                    item_bool("levodopa-yes", mds.levodopa_taken),
                    item_bool("dyskinesia-no-a", !mds.dyskinesia_on_a),
                    item_bool("dyskinesia-no-b", !mds.dyskinesia_on_b),
                    item_bool("dyskinesia-yes-a", mds.dyskinesia_on_a),
                    item_bool("dyskinesia-yes-b", mds.dyskinesia_on_b),
                    item_bool("influence-no-a", true),
                    item_bool("influence-no-b", true),
                ],
            ),
        ],
    )
}

fn mds_part_iv_response(part_iv: &MdsPartIvData) -> Value {
    item_with_children(
        "page-4",
        vec![
            item_u32("4.1", part_iv.items["4.1"]),
            item_u32("4.2", part_iv.items["4.2"]),
            item_u32("4.3", part_iv.items["4.3"]),
            item_u32("4.4", part_iv.items["4.4"]),
            item_u32("4.5", part_iv.items["4.5"]),
            item_u32("4.6", part_iv.items["4.6"]),
            item_u32("part-iv-total", part_iv.total),
            item_with_children(
                "part-iv-supporting-calculations",
                vec![
                    item_u32("waking-hours", part_iv.waking_hours),
                    item_u32("dyskinesia-hours", part_iv.dyskinesia_hours),
                    item_u32("dyskinesia-percent", part_iv.dyskinesia_percent),
                    item_u32("off-hours", part_iv.off_hours),
                    item_u32("off-percent", part_iv.off_percent),
                    item_u32("dystonia-hours", part_iv.dystonia_hours),
                    item_u32("dystonia-percent-of-off", part_iv.dystonia_percent_of_off),
                ],
            ),
        ],
    )
}

fn page2_summary_response(summary: &Page2SummaryData) -> Value {
    let mut condition_children = Vec::new();
    for condition in [
        "stim_on_med_off",
        "stim_on_med_on",
        "stim_off_med_off",
        "stim_off_med_on",
    ] {
        let gait = &summary.gait_rite[condition];
        condition_children.push(item_with_children(
            condition,
            vec![
                item_u32("berg-balance", summary.berg_balance[condition]),
                item_u32("fog-ziegler", summary.fog_ziegler[condition]),
                item_bool("gait-rite-done", summary.gait_rite_done[condition]),
                item_value("walk-1-seconds", &gait.walk_1_seconds, "decimal"),
                item_u32("walk-1-steps", gait.walk_1_steps),
                item_u32("walk-1-freezing", gait.walk_1_freezing),
                item_value("walk-2-seconds", &gait.walk_2_seconds, "decimal"),
                item_u32("walk-2-steps", gait.walk_2_steps),
                item_u32("walk-2-freezing", gait.walk_2_freezing),
                item_value("mean-seconds", &gait.mean_seconds, "decimal"),
                item_value("mean-steps", &gait.mean_steps, "decimal"),
                item_u32("mean-freezing", gait.mean_freezing),
                item_u32("schwab-england", summary.schwab_england[condition]),
            ],
        ));
    }

    item_with_children(
        "page-2-summary",
        vec![
            item_u32("bdi-ii", summary.bdi_ii),
            item_u32("fog-q", summary.fog_q),
            item_u32("nms", summary.nms),
            item_u32("ipq-icd", summary.ipq_icd),
            item_u32("ipq", summary.ipq),
            item_u32("lars", summary.lars),
            item_u32("mfis", summary.mfis),
            item_u32("pdss", summary.pdss),
            item_with_children(
                "pdq39",
                summary
                    .pdq39
                    .iter()
                    .map(|(key, value)| item_value(key, value, "decimal"))
                    .collect(),
            ),
            item_with_children("conditions", condition_children),
        ],
    )
}

fn item_with_children(link_id: &str, children: Vec<Value>) -> Value {
    json!({
        "linkId": link_id,
        "item": children,
    })
}

fn item_u32(link_id: &str, value: u32) -> Value {
    json!({
        "linkId": link_id,
        "answer": [{"valueInteger": value}],
    })
}

fn item_bool(link_id: &str, value: bool) -> Value {
    json!({
        "linkId": link_id,
        "answer": [{"valueBoolean": value}],
    })
}

fn item_value(link_id: &str, value: &str, value_type: &str) -> Value {
    if value.is_empty() || value == "-" {
        return json!({ "linkId": link_id });
    }

    match value_type {
        "boolean" => item_bool(link_id, bool_from_string(value)),
        "date" => json!({ "linkId": link_id, "answer": [{"valueDate": value}] }),
        "decimal" => json!({
            "linkId": link_id,
            "answer": [{"valueDecimal": decimal_from_string(value)}],
        }),
        "integer" => json!({
            "linkId": link_id,
            "answer": [{"valueInteger": value.parse::<u32>().expect("invalid integer answer")}],
        }),
        "string" => json!({ "linkId": link_id, "answer": [{"valueString": value}] }),
        "time" => json!({ "linkId": link_id, "answer": [{"valueTime": value}] }),
        _ => panic!("unsupported FHIR answer type: {value_type}"),
    }
}

fn fhir_date(value: &str) -> String {
    let mut parts = value.split('.');
    let day = parts.next().expect("missing day");
    let month = parts.next().expect("missing month");
    let year = parts.next().expect("missing year");
    format!("{year}-{month}-{day}")
}

fn fhir_time(value: &str) -> String {
    format!("{value}:00")
}

fn bool_from_string(value: &str) -> bool {
    value.eq_ignore_ascii_case("true")
}

fn decimal_from_string(value: &str) -> f64 {
    value
        .replace(',', ".")
        .parse::<f64>()
        .expect("invalid decimal answer")
}

fn target_from_case(case: &CaseRecord) -> String {
    if bool_from_string(&case.circle_stn) {
        "STN".to_string()
    } else {
        "not-marked".to_string()
    }
}

fn write_quality_control_reports(
    cases: &[CaseRecord],
    out_dir: &Path,
    template_set: TemplateSet,
) -> std::io::Result<()> {
    let mut errors = Vec::new();
    let warnings: Vec<String> = Vec::new();
    let mut seen_ids = HashSet::new();

    for case in cases {
        if !seen_ids.insert(case.case_id.clone()) {
            errors.push(format!(
                "case {}: duplicate case id {}",
                case.case_number, case.case_id
            ));
        }

        let pdf_path = out_dir.join(format!(
            "use_case_{}_{}.pdf",
            case.case_number, case.case_id
        ));
        if !pdf_path.exists() {
            errors.push(format!(
                "case {}: missing PDF {}",
                case.case_number,
                pdf_path.display()
            ));
        }

        let fhir_path = out_dir.join("fhir_responses").join(format!(
            "use_case_{}_{}_questionnaire_response.json",
            case.case_number, case.case_id
        ));
        if !fhir_path.exists() {
            errors.push(format!(
                "case {}: missing FHIR response {}",
                case.case_number,
                fhir_path.display()
            ));
            continue;
        }

        let response_text = fs::read_to_string(&fhir_path)?;
        let response: Value = match serde_json::from_str(&response_text) {
            Ok(value) => value,
            Err(err) => {
                errors.push(format!(
                    "case {}: invalid FHIR JSON: {err}",
                    case.case_number
                ));
                continue;
            }
        };
        validate_fhir_response(case, &response, &mut errors);
    }

    let passed = errors.is_empty();
    let report = json!({
        "cases_checked": cases.len(),
        "overall_result": if passed { "PASS" } else { "FAIL" },
        "errors": errors,
        "warnings": warnings,
        "unique_case_ids": seen_ids.len(),
        "score_summary": score_summary(cases),
        "dbs_systems": dbs_system_counts(cases),
        "template_set": template_set.as_str(),
        "rendering_profile": {
            "main_language": "Rust",
            "template_strategy": "cleaned background plus generated answer overlay",
            "handwriting_scope": "one handwriting profile per generated PDF packet",
            "ink_variation": "case-level black or blue pen-like colour with controlled opacity",
            "grid_strategy": "preserve the cleaned clinical template; do not redraw dense grids during answer rendering"
        },
        "validator": "rust",
    });

    fs::write(
        out_dir.join("validation_report.json"),
        serde_json::to_string_pretty(&report).expect("failed to serialize validation report"),
    )?;
    fs::write(
        out_dir.join("quality_control_report.json"),
        serde_json::to_string_pretty(&report).expect("failed to serialize quality-control report"),
    )?;
    fs::write(
        out_dir.join("quality_control_summary.md"),
        quality_control_markdown(cases, &report),
    )?;

    println!(
        "Rust validated {} cases: {}",
        cases.len(),
        if passed { "PASS" } else { "FAIL" }
    );
    println!(
        "Quality-control summary: {}",
        out_dir.join("quality_control_summary.md").display()
    );

    if !passed {
        panic!("Rust generated-case validation failed");
    }

    Ok(())
}

fn validate_fhir_response(case: &CaseRecord, response: &Value, errors: &mut Vec<String>) {
    let prefix = format!("case {}", case.case_number);
    if response.get("resourceType").and_then(Value::as_str) != Some("QuestionnaireResponse") {
        errors.push(format!(
            "{prefix}: resourceType must be QuestionnaireResponse"
        ));
    }
    if response.get("status").and_then(Value::as_str) != Some("completed") {
        errors.push(format!("{prefix}: status must be completed"));
    }
    let subject_id = response
        .pointer("/subject/identifier/value")
        .and_then(Value::as_str);
    if subject_id != Some(case.case_id.as_str()) {
        errors.push(format!(
            "{prefix}: subject identifier does not match case id"
        ));
    }

    expect_string_answer(response, "patient-id", &case.case_id, &prefix, errors);
    expect_string_answer(
        response,
        "exam-date",
        &fhir_date(&case.exam_date),
        &prefix,
        errors,
    );
    expect_string_answer(response, "examiner", &case.examiner, &prefix, errors);
    expect_string_answer(
        response,
        "op-date",
        &fhir_date(&case.op_date),
        &prefix,
        errors,
    );
    expect_string_answer(
        response,
        "birth-date",
        &fhir_date(&case.birth_date),
        &prefix,
        errors,
    );
    expect_int_answer(
        response,
        "part-iv-total",
        case.mds_part_iv.total as i64,
        &prefix,
        errors,
    );
    for col in ["a", "b", "c", "d"] {
        expect_int_answer(
            response,
            &format!("fog-total-{col}"),
            case.fog.totals[col] as i64,
            &prefix,
            errors,
        );
    }
    expect_int_answer(
        response,
        "part-iii-a-total",
        case.mds.totals["part_iii_a"] as i64,
        &prefix,
        errors,
    );
    expect_int_answer(
        response,
        "part-iii-b-total",
        case.mds.totals["part_iii_b"] as i64,
        &prefix,
        errors,
    );
}

fn expect_string_answer(
    response: &Value,
    link_id: &str,
    expected: &str,
    prefix: &str,
    errors: &mut Vec<String>,
) {
    let actual = find_answer(response, link_id).and_then(|answer| {
        answer
            .get("valueString")
            .or_else(|| answer.get("valueDate"))
            .or_else(|| answer.get("valueTime"))
            .and_then(Value::as_str)
    });
    if actual != Some(expected) {
        errors.push(format!(
            "{prefix}: {link_id} expected {expected}, found {:?}",
            actual
        ));
    }
}

fn expect_int_answer(
    response: &Value,
    link_id: &str,
    expected: i64,
    prefix: &str,
    errors: &mut Vec<String>,
) {
    let actual = find_answer(response, link_id)
        .and_then(|answer| answer.get("valueInteger"))
        .and_then(Value::as_i64);
    if actual != Some(expected) {
        errors.push(format!(
            "{prefix}: {link_id} expected {expected}, found {:?}",
            actual
        ));
    }
}

fn find_answer<'a>(node: &'a Value, link_id: &str) -> Option<&'a Value> {
    if node.get("linkId").and_then(Value::as_str) == Some(link_id) {
        return node
            .get("answer")
            .and_then(Value::as_array)
            .and_then(|answers| answers.first());
    }
    if let Some(items) = node.get("item").and_then(Value::as_array) {
        for item_node in items {
            if let Some(answer) = find_answer(item_node, link_id) {
                return Some(answer);
            }
        }
    }
    None
}

fn score_summary(cases: &[CaseRecord]) -> Value {
    json!({
        "moca": stats_from_strings(cases.iter().map(|case| case.moca_score.as_str())),
        "mattis": stats_from_strings(cases.iter().map(|case| case.mattis_score.as_str())),
        "mds_updrs_iii_medication_off": stats_from_u32(cases.iter().map(|case| case.mds.totals["part_iii_a"])),
        "mds_updrs_iii_medication_on": stats_from_u32(cases.iter().map(|case| case.mds.totals["part_iii_b"])),
        "mds_updrs_iv": stats_from_u32(cases.iter().map(|case| case.mds_part_iv.total)),
        "fog_combined_totals": stats_from_u32(cases.iter().map(|case| case.fog.totals.values().sum::<u32>())),
        "fog_stimulation_on_medication_off": stats_from_u32(cases.iter().map(|case| case.fog.totals["a"])),
        "fog_stimulation_on_medication_on": stats_from_u32(cases.iter().map(|case| case.fog.totals["b"])),
        "fog_stimulation_off_medication_off": stats_from_u32(cases.iter().map(|case| case.fog.totals["c"])),
        "fog_stimulation_off_medication_on": stats_from_u32(cases.iter().map(|case| case.fog.totals["d"])),
    })
}

fn stats_from_strings<'a>(values: impl Iterator<Item = &'a str>) -> Value {
    stats_from_f64(values.filter_map(|value| {
        if value == "-" {
            None
        } else {
            value.parse::<f64>().ok()
        }
    }))
}

fn stats_from_u32(values: impl Iterator<Item = u32>) -> Value {
    stats_from_f64(values.map(|value| value as f64))
}

fn stats_from_f64(values: impl Iterator<Item = f64>) -> Value {
    let mut sorted: Vec<f64> = values.collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("scores must be comparable"));
    if sorted.is_empty() {
        return json!({"count": 0});
    }

    let count = sorted.len();
    let sum: f64 = sorted.iter().sum();
    let median = if count % 2 == 0 {
        (sorted[count / 2 - 1] + sorted[count / 2]) / 2.0
    } else {
        sorted[count / 2]
    };

    json!({
        "count": count,
        "minimum": sorted[0],
        "maximum": sorted[count - 1],
        "mean": round_two(sum / count as f64),
        "median": round_two(median),
    })
}

fn dbs_system_counts(cases: &[CaseRecord]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for case in cases {
        *counts.entry(case.dbs_system.clone()).or_insert(0) += 1;
    }
    counts
}

fn quality_control_markdown(cases: &[CaseRecord], report: &Value) -> String {
    let errors = report
        .get("errors")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let warnings = report
        .get("warnings")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let result = report
        .get("overall_result")
        .and_then(Value::as_str)
        .unwrap_or("UNKNOWN");
    let unique_ids = report
        .get("unique_case_ids")
        .and_then(Value::as_u64)
        .unwrap_or(0);

    let mut text = format!(
        "# Generated Dataset Quality Control\n\n- Cases checked: {}\n- Overall result: {}\n- Errors: {}\n- Warnings: {}\n- Unique case IDs: {}\n- Validator: Rust\n\n",
        cases.len(),
        result,
        errors,
        warnings,
        unique_ids
    );
    text.push_str("## Score Summary\n\n");
    text.push_str("| Measure | Count | Minimum | Maximum | Mean | Median |\n");
    text.push_str("|---|---:|---:|---:|---:|---:|\n");
    for (label, key) in [
        ("MoCA", "moca"),
        ("Mattis", "mattis"),
        (
            "MDS-UPDRS III medication OFF",
            "mds_updrs_iii_medication_off",
        ),
        ("MDS-UPDRS III medication ON", "mds_updrs_iii_medication_on"),
        ("MDS-UPDRS IV", "mds_updrs_iv"),
        ("FOG combined totals", "fog_combined_totals"),
        (
            "FOG stimulation ON / medication OFF",
            "fog_stimulation_on_medication_off",
        ),
        (
            "FOG stimulation ON / medication ON",
            "fog_stimulation_on_medication_on",
        ),
        (
            "FOG stimulation OFF / medication OFF",
            "fog_stimulation_off_medication_off",
        ),
        (
            "FOG stimulation OFF / medication ON",
            "fog_stimulation_off_medication_on",
        ),
    ] {
        let stats = &report["score_summary"][key];
        text.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            label,
            stats["count"],
            stats.get("minimum").map(format_stat).unwrap_or_default(),
            stats.get("maximum").map(format_stat).unwrap_or_default(),
            stats.get("mean").map(format_stat).unwrap_or_default(),
            stats.get("median").map(format_stat).unwrap_or_default(),
        ));
    }

    text.push_str("\n## DBS Systems\n\n");
    for (system, count) in dbs_system_counts(cases) {
        text.push_str(&format!("- {system}: {count}\n"));
    }
    text
}

fn format_stat(value: &Value) -> String {
    if let Some(number) = value.as_f64() {
        if (number - number.round()).abs() < 0.001 {
            format!("{}", number.round() as i64)
        } else {
            format!("{:.2}", number)
        }
    } else {
        String::new()
    }
}

fn round_two(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn generate_cases(count: usize) -> Vec<CaseRecord> {
    let mut rng = StdRng::seed_from_u64(105_616);
    let mut used_ids = HashSet::new();
    let mut cases = Vec::with_capacity(count);
    let start = SimpleDate::new(2021, 1, 1);
    let end = SimpleDate::new(2025, 12, 15);
    let span_days = days_from_civil(end.year, end.month, end.day)
        - days_from_civil(start.year, start.month, start.day);
    let systems = dbs_systems();
    let profiles = handwriting_profiles();
    let examiners = [
        "M.K.", "A.S.", "J.H.", "L.B.", "T.W.", "N.R.", "C.M.", "S.K.",
    ];
    let first_names = [
        "Anna", "Maria", "Karin", "Petra", "Sabine", "Thomas", "Michael", "Hans", "Peter", "Klaus",
        "Monika", "Ursula", "Heike", "Ralf", "Jens", "Birgit",
    ];
    let last_names = [
        "Meyer",
        "Schneider",
        "Fischer",
        "Weber",
        "Becker",
        "Hoffmann",
        "Wagner",
        "Schulz",
        "Koch",
        "Bauer",
        "Richter",
        "Klein",
    ];
    let streets = [
        "Martinistr.",
        "Eppendorfer Weg",
        "Hoheluftchaussee",
        "Frickestr.",
        "Hegestr.",
        "Osterstr.",
        "Kellinghusenstr.",
        "Lokstedter Steindamm",
    ];
    let postal_codes = ["20249", "20251", "20253", "20255", "22529", "22301"];
    let districts = [
        "Eppendorf",
        "Winterhude",
        "Hoheluft",
        "Lokstedt",
        "Altona",
        "Harvestehude",
    ];
    let doctor_last_names = [
        "Meyer", "Schulz", "Becker", "Koch", "Hoffmann", "Wagner", "Fischer", "Brandt",
    ];

    for index in 1..=count {
        let case_id = loop {
            let id = rng.gen_range(100_000..=999_999).to_string();
            if used_ids.insert(id.clone()) {
                break id;
            }
        };

        let exam_date = start.add_days(rng.gen_range(0..=span_days));
        let op_date = exam_date.add_days(-rng.gen_range(165..=205));
        let age_at_op = rng.gen_range(48..=78);
        let birth_date = SimpleDate::new(
            op_date.year - age_at_op,
            rng.gen_range(1..=12),
            rng.gen_range(1..=28),
        );

        let madopar_minutes = choose(&mut rng, &[480, 510, 540]);
        let motilium_minutes = madopar_minutes - choose(&mut rng, &[20, 30]);
        let t1_minutes = madopar_minutes - choose(&mut rng, &[10, 15]);
        let t2_minutes = madopar_minutes + choose(&mut rng, &[60, 75, 90]);
        let madopar_dose_mg = choose(&mut rng, &[100, 150, 200]);

        let moca_done = rng.gen_bool(0.86);
        let mattis_done = rng.gen_bool(0.78);
        let patient_questionnaires_done = rng.gen_bool(0.92);
        let examiner = examiners[(index - 1) % examiners.len()].to_string();
        let patient_name = format!(
            "{} {}",
            choose(&mut rng, &first_names),
            choose(&mut rng, &last_names)
        );
        let patient_address = format!(
            "{} {} Hamburg {}",
            choose(&mut rng, &streets),
            rng.gen_range(1..=96),
            choose(&mut rng, &postal_codes)
        );
        let patient_phone = format!(
            "040 {} {}",
            rng.gen_range(3000..=8999),
            rng.gen_range(1000..=9999)
        );
        let referring_doctor = format!(
            "Dr. {} {}",
            choose(&mut rng, &doctor_last_names),
            choose(&mut rng, &districts)
        );

        let system = choose_weighted_system(&mut rng, &systems);
        let left_amplitude = round_one(rng.gen_range(system.amplitude_min..=system.amplitude_max));
        let right_amplitude = round_one(
            (left_amplitude + rng.gen_range(-0.3..=0.3))
                .max(system.amplitude_min)
                .min(system.amplitude_max),
        );

        let left_contact_base = choose(&mut rng, system.contacts);
        let left_contact = format!(
            "{}{}",
            left_contact_base,
            choose(&mut rng, system.contact_suffixes)
        );
        let right_pool: Vec<&str> = system
            .contacts
            .iter()
            .copied()
            .filter(|contact| !left_contact.contains(contact))
            .collect();
        let right_contact_base = if right_pool.is_empty() {
            choose(&mut rng, system.contacts)
        } else {
            choose(&mut rng, &right_pool)
        };
        let right_contact = format!(
            "{}{}",
            right_contact_base,
            choose(&mut rng, system.contact_suffixes)
        );

        let left_polarity = choose(&mut rng, system.polarities);
        let right_polarity = if left_polarity == "C+" {
            left_polarity
        } else {
            choose(&mut rng, system.polarities)
        };

        let moca_score = if moca_done {
            rng.gen_range(22..=30).to_string()
        } else {
            "-".to_string()
        };
        let mattis_score = if mattis_done {
            rng.gen_range(134..=144).to_string()
        } else {
            "-".to_string()
        };

        let handwriting_profile = (index - 1) % profiles.len();
        let profile = profiles[handwriting_profile];
        let pen_color = (index - 1) % 2;
        let stroke_style = generate_stroke_style(&mut rng, handwriting_profile);
        let fog = generate_fog_scores(&mut rng);
        let mds = generate_mds_scores(&mut rng);
        let mds_part_iv = generate_mds_part_iv(&mut rng);
        let page2_summary = generate_page2_summary(&mut rng);

        cases.push(CaseRecord {
            case_number: format!("{:03}", index),
            case_id,
            patient_name,
            patient_address,
            patient_phone,
            referring_doctor,
            exam_date: exam_date.format(),
            examiner,
            op_date: op_date.format(),
            birth_date: birth_date.format(),
            motilium_time: format_minutes(motilium_minutes),
            t1_time: format_minutes(t1_minutes),
            madopar_dose_mg: madopar_dose_mg.to_string(),
            madopar_time: format_minutes(madopar_minutes),
            t2_time: format_minutes(t2_minutes),
            motor_scores_done: "true".to_string(),
            moca_done: moca_done.to_string(),
            mattis_done: mattis_done.to_string(),
            patient_questionnaires_done: patient_questionnaires_done.to_string(),
            medication_plan_done: "true".to_string(),
            dbs_system: system.name.to_string(),
            program_number: choose(&mut rng, system.program_numbers).to_string(),
            left_polarity: left_polarity.to_string(),
            right_polarity: right_polarity.to_string(),
            left_contact,
            right_contact,
            left_pulse_width_us: choose(&mut rng, system.pulse_widths).to_string(),
            right_pulse_width_us: choose(&mut rng, system.pulse_widths).to_string(),
            left_frequency_hz: choose(&mut rng, system.frequencies).to_string(),
            right_frequency_hz: choose(&mut rng, system.frequencies).to_string(),
            left_amplitude_ma: format_decimal_comma(left_amplitude),
            right_amplitude_ma: format_decimal_comma(right_amplitude),
            circle_stn: system.circle_stn.to_string(),
            circle_prae_op: rng.gen_bool(0.08).to_string(),
            moca_score,
            mattis_score,
            handwriting_font: profile.font.to_string(),
            handwriting_profile: handwriting_profile.to_string(),
            handwriting_size_scale: format!(
                "{:.3}",
                rng.gen_range(profile.size_min..=profile.size_max)
            ),
            pen_color: pen_color.to_string(),
            stroke_style,
            page2_summary,
            fog,
            mds,
            mds_part_iv,
        });
    }

    cases
}

fn generate_mds_part_iv(rng: &mut StdRng) -> MdsPartIvData {
    let waking_hours = rng.gen_range(13..=17);

    let requested_dyskinesia_score = choose_weighted_index(rng, &[58, 25, 11, 5, 1]) as u32;
    let dyskinesia_hours =
        choose_hours_for_duration_score(rng, waking_hours, requested_dyskinesia_score);
    let dyskinesia_percent = rounded_percent(dyskinesia_hours, waking_hours);
    let score_41 = duration_score(dyskinesia_percent);
    let score_42 = related_impairment_score(rng, score_41, 0.72);

    let requested_off_score = choose_weighted_index(rng, &[45, 31, 16, 7, 1]) as u32;
    let off_hours = choose_hours_for_duration_score(rng, waking_hours, requested_off_score);
    let off_percent = rounded_percent(off_hours, waking_hours);
    let score_43 = duration_score(off_percent);
    let score_44 = related_impairment_score(rng, score_43, 0.78);
    let score_45 = related_impairment_score(rng, score_43, 0.68);

    let requested_dystonia_score = if off_hours == 0 {
        0
    } else {
        choose_weighted_index(rng, &[66, 23, 8, 2, 1]) as u32
    };
    let dystonia_hours = choose_hours_for_duration_score(rng, off_hours, requested_dystonia_score);
    let dystonia_percent_of_off = rounded_percent(dystonia_hours, off_hours);
    let score_46 = duration_score(dystonia_percent_of_off);

    let items = BTreeMap::from([
        ("4.1".to_string(), score_41),
        ("4.2".to_string(), score_42),
        ("4.3".to_string(), score_43),
        ("4.4".to_string(), score_44),
        ("4.5".to_string(), score_45),
        ("4.6".to_string(), score_46),
    ]);
    let total = items.values().sum();

    MdsPartIvData {
        items,
        total,
        waking_hours,
        dyskinesia_hours,
        dyskinesia_percent,
        off_hours,
        off_percent,
        dystonia_hours,
        dystonia_percent_of_off,
    }
}

fn generate_page2_summary(rng: &mut StdRng) -> Page2SummaryData {
    let severity = rng.gen_range(0.15..=0.75);
    let bdi_ii = scaled_score(rng, severity, 63, 0.35, 0.16);
    let fog_q = scaled_score(rng, severity, 24, 0.42, 0.18);
    let nms = scaled_score(rng, severity, 80, 0.30, 0.14);
    let ipq_icd = scaled_score(rng, severity, 64, 0.22, 0.16);
    let ipq = scaled_score(rng, severity, 112, 0.34, 0.18);
    let lars = scaled_score(rng, severity, 36, 0.36, 0.16);
    let mfis = scaled_score(rng, severity, 84, 0.40, 0.18);
    let pdss = (60_i32 - scaled_score(rng, severity, 35, 0.44, 0.16) as i32).clamp(18, 60) as u32;

    let mut pdq39 = BTreeMap::new();
    for key in ["si", "mobi", "adl", "ew", "stig", "su", "kog", "kom", "ku"] {
        let value = (severity * 65.0 + rng.gen_range(-14.0..=14.0)).clamp(0.0, 95.0);
        pdq39.insert(key.to_string(), format_decimal_comma(round_to_half(value)));
    }

    let worst_berg = rng.gen_range(18..=27);
    let best_berg = (worst_berg + rng.gen_range(1..=5)).min(28);
    let med_berg = (best_berg + rng.gen_range(0..=2)).min(28);
    let stim_only_berg = (worst_berg + rng.gen_range(0..=3)).min(28);
    let mut berg_balance = BTreeMap::new();
    berg_balance.insert("stim_on_med_off".to_string(), stim_only_berg);
    berg_balance.insert("stim_on_med_on".to_string(), med_berg);
    berg_balance.insert("stim_off_med_off".to_string(), worst_berg);
    berg_balance.insert("stim_off_med_on".to_string(), best_berg.max(worst_berg));

    let base_fog: u32 = rng.gen_range(0..=12);
    let mut fog_ziegler = BTreeMap::new();
    fog_ziegler.insert(
        "stim_on_med_off".to_string(),
        base_fog.saturating_sub(rng.gen_range(1..=3)),
    );
    fog_ziegler.insert(
        "stim_on_med_on".to_string(),
        base_fog.saturating_sub(rng.gen_range(2..=5)),
    );
    fog_ziegler.insert(
        "stim_off_med_off".to_string(),
        base_fog + rng.gen_range(0..=5),
    );
    fog_ziegler.insert(
        "stim_off_med_on".to_string(),
        base_fog.saturating_sub(rng.gen_range(0..=2)),
    );

    let completed_off = rng.gen_bool(0.45);
    let mut gait_rite_done = BTreeMap::new();
    gait_rite_done.insert("stim_on_med_off".to_string(), true);
    gait_rite_done.insert("stim_on_med_on".to_string(), true);
    gait_rite_done.insert("stim_off_med_off".to_string(), completed_off);
    gait_rite_done.insert(
        "stim_off_med_on".to_string(),
        completed_off && rng.gen_bool(0.75),
    );

    let mut gait_rite = BTreeMap::new();
    for key in [
        "stim_on_med_off",
        "stim_on_med_on",
        "stim_off_med_off",
        "stim_off_med_on",
    ] {
        let done = *gait_rite_done.get(key).unwrap_or(&false);
        gait_rite.insert(
            key.to_string(),
            if done {
                generate_gait_rite_condition(rng, severity, key)
            } else {
                blank_gait_rite_condition()
            },
        );
    }

    let mut schwab_england = BTreeMap::new();
    schwab_england.insert("stim_on_med_off".to_string(), choose(rng, &[70, 80, 90]));
    schwab_england.insert("stim_on_med_on".to_string(), choose(rng, &[80, 90, 100]));
    schwab_england.insert(
        "stim_off_med_off".to_string(),
        choose(rng, &[50, 60, 70, 80]),
    );
    schwab_england.insert("stim_off_med_on".to_string(), choose(rng, &[70, 80, 90]));

    Page2SummaryData {
        bdi_ii,
        fog_q,
        nms,
        ipq_icd,
        ipq,
        lars,
        mfis,
        pdss,
        pdq39,
        berg_balance,
        fog_ziegler,
        gait_rite_done,
        gait_rite,
        schwab_england,
    }
}

fn scaled_score(rng: &mut StdRng, severity: f64, max_score: u32, center: f64, noise: f64) -> u32 {
    ((severity * center + rng.gen_range(-noise..=noise)).clamp(0.0, 1.0) * max_score as f64).round()
        as u32
}

fn round_to_half(value: f64) -> f64 {
    (value * 2.0).round() / 2.0
}

fn generate_gait_rite_condition(
    rng: &mut StdRng,
    severity: f64,
    condition: &str,
) -> GaitRiteConditionData {
    let condition_shift = match condition {
        "stim_on_med_on" => -0.12,
        "stim_on_med_off" => -0.05,
        "stim_off_med_on" => 0.04,
        _ => 0.14,
    };
    let effective_severity = (severity + condition_shift).clamp(0.0, 1.0);
    let base_seconds = 9.8 + effective_severity * 7.0 + rng.gen_range(-0.8..=0.8);
    let walk_1_seconds = round_one(base_seconds);
    let walk_2_seconds = round_one(base_seconds + rng.gen_range(-0.9..=0.9));
    let walk_1_steps = (18.0 + effective_severity * 12.0 + rng.gen_range(-2.0..=2.0))
        .round()
        .clamp(16.0, 36.0) as u32;
    let walk_2_steps = (walk_1_steps as f64 + rng.gen_range(-3.0..=3.0))
        .round()
        .clamp(16.0, 38.0) as u32;
    let freeze_chance = (effective_severity * 0.34).clamp(0.02, 0.45);
    let walk_1_freezing = if rng.gen_bool(freeze_chance) {
        rng.gen_range(1..=2)
    } else {
        0
    };
    let walk_2_freezing = if rng.gen_bool(freeze_chance) {
        rng.gen_range(1..=2)
    } else {
        0
    };
    let mean_seconds = round_one((walk_1_seconds + walk_2_seconds) / 2.0);
    let mean_steps = round_to_half((walk_1_steps + walk_2_steps) as f64 / 2.0);

    GaitRiteConditionData {
        walk_1_seconds: format_decimal_comma(walk_1_seconds),
        walk_1_steps,
        walk_1_freezing,
        walk_2_seconds: format_decimal_comma(walk_2_seconds),
        walk_2_steps,
        walk_2_freezing,
        mean_seconds: format_decimal_comma(mean_seconds),
        mean_steps: format_decimal_comma(mean_steps),
        mean_freezing: walk_1_freezing + walk_2_freezing,
    }
}

fn blank_gait_rite_condition() -> GaitRiteConditionData {
    GaitRiteConditionData {
        walk_1_seconds: String::new(),
        walk_1_steps: 0,
        walk_1_freezing: 0,
        walk_2_seconds: String::new(),
        walk_2_steps: 0,
        walk_2_freezing: 0,
        mean_seconds: String::new(),
        mean_steps: String::new(),
        mean_freezing: 0,
    }
}

fn rounded_percent(numerator: u32, denominator: u32) -> u32 {
    if denominator == 0 {
        0
    } else {
        ((numerator * 100) as f64 / denominator as f64).round() as u32
    }
}

fn duration_score(percent: u32) -> u32 {
    match percent {
        0 => 0,
        1..=25 => 1,
        26..=50 => 2,
        51..=75 => 3,
        _ => 4,
    }
}

fn choose_hours_for_duration_score(rng: &mut StdRng, total_hours: u32, score: u32) -> u32 {
    if total_hours == 0 || score == 0 {
        return 0;
    }

    let candidates: Vec<u32> = (1..=total_hours)
        .filter(|hours| duration_score(rounded_percent(*hours, total_hours)) == score)
        .collect();

    if candidates.is_empty() {
        0
    } else {
        candidates[rng.gen_range(0..candidates.len())]
    }
}

fn related_impairment_score(rng: &mut StdRng, duration: u32, same_score_probability: f64) -> u32 {
    if duration == 0 {
        // Preserve the random stream while preventing an impairment score
        // when the corresponding complication has zero recorded duration.
        let _ = rng.gen_bool(0.92);
        return 0;
    }
    if rng.gen_bool(same_score_probability) {
        duration
    } else if rng.gen_bool(0.5) {
        duration.saturating_sub(1)
    } else {
        (duration + 1).min(4)
    }
}

fn generate_stroke_style(rng: &mut StdRng, profile_index: usize) -> StrokeStyle {
    let base_slant = match profile_index % 5 {
        0 => 0.00,
        1 => -0.05,
        2 => 0.08,
        3 => 0.03,
        _ => -0.09,
    };
    let base_width = match profile_index % 4 {
        0 => 0.96,
        1 => 0.88,
        2 => 1.08,
        _ => 1.00,
    };
    let base_height = match profile_index % 3 {
        0 => 1.00,
        1 => 0.92,
        _ => 1.08,
    };

    StrokeStyle {
        slant: round_three(base_slant + rng.gen_range(-0.050..=0.050)),
        width_scale: round_three(base_width + rng.gen_range(-0.055..=0.055)),
        height_scale: round_three(base_height + rng.gen_range(-0.045..=0.045)),
        stroke_width: round_three(rng.gen_range(0.72..=1.04)),
        jitter: round_three(rng.gen_range(0.014..=0.034)),
        rotation_deg: round_three(rng.gen_range(-1.6..=1.6)),
        digit_spacing: round_three(rng.gen_range(0.015..=0.090)),
        opacity: rng.gen_range(188..=228),
        // Graves-style sequence controls. Higher bias favors legibility,
        // while temperature broadens the sampled pen trajectory.
        sampling_temperature: round_three(rng.gen_range(0.82..=1.45)),
        style_bias: round_three(rng.gen_range(0.62..=1.08)),
        trajectory_correlation: round_three(rng.gen_range(0.48..=0.82)),
        velocity_smoothing: round_three(rng.gen_range(0.48..=0.78)),
        pressure_variation: round_three(rng.gen_range(0.16..=0.34)),
        baseline_wave: round_three(rng.gen_range(0.30..=0.92)),
        // Restrained Augraphy-inspired ink effects. These are applied only to
        // handwriting so the printed form and grid remain sharp.
        ink_bleed: round_three(rng.gen_range(0.015..=0.08)),
        ink_mottling: round_three(rng.gen_range(0.025..=0.10)),
        dry_pen: round_three(rng.gen_range(0.025..=0.12)),
        paper_absorption: round_three(rng.gen_range(0.025..=0.09)),
    }
}

fn generate_mds_scores(rng: &mut StdRng) -> MdsData {
    let mut part_ia = BTreeMap::new();
    for link_id in ["1.1", "1.2", "1.3", "1.4", "1.5", "1.6"] {
        part_ia.insert(
            link_id.to_string(),
            choose_weighted_index(rng, &[42, 34, 18, 6]) as u32,
        );
    }

    let mut part_i = BTreeMap::new();
    for link_id in ["1.7", "1.8", "1.9", "1.10", "1.11", "1.12", "1.13"] {
        part_i.insert(
            link_id.to_string(),
            choose_weighted_index(rng, &[38, 34, 20, 8]) as u32,
        );
    }

    let mut part_ii = BTreeMap::new();
    for link_id in [
        "2.1", "2.2", "2.3", "2.4", "2.5", "2.6", "2.7", "2.8", "2.9", "2.10", "2.11", "2.12",
        "2.13",
    ] {
        part_ii.insert(
            link_id.to_string(),
            choose_weighted_index(rng, &[36, 36, 20, 8]) as u32,
        );
    }

    let mut part_iii = BTreeMap::new();
    for link_id in [
        "3.1", "3.2", "3.3a", "3.3b", "3.3c", "3.3d", "3.3e", "3.4a", "3.4b", "3.5a", "3.5b",
        "3.6a", "3.6b", "3.7a", "3.7b", "3.8a", "3.8b", "3.9", "3.10", "3.11", "3.12", "3.13",
        "3.14", "3.15a", "3.15b", "3.16a", "3.16b", "3.17a", "3.17b", "3.17c", "3.17d", "3.17e",
        "3.18",
    ] {
        let on_med_off = choose_weighted_index(rng, &[42, 34, 18, 6]) as u32;
        let on_med_on = on_med_off.saturating_sub(if rng.gen_bool(0.55) { 1 } else { 0 });
        let mut row = BTreeMap::new();
        row.insert("a".to_string(), on_med_off);
        row.insert("b".to_string(), on_med_on);
        part_iii.insert(link_id.to_string(), row);
    }

    let total_ia: u32 = part_ia.values().sum();
    let total_i: u32 = part_i.values().sum();
    let total_ii: u32 = part_ii.values().sum();
    let total_iii_a: u32 = part_iii.values().map(|row| row["a"]).sum();
    let total_iii_b: u32 = part_iii.values().map(|row| row["b"]).sum();

    MdsData {
        part_ia,
        part_i,
        part_ii,
        part_iii,
        totals: BTreeMap::from([
            ("part_ia".to_string(), total_ia),
            ("part_i".to_string(), total_i),
            ("part_ii".to_string(), total_ii),
            ("part_iii_a".to_string(), total_iii_a),
            ("part_iii_b".to_string(), total_iii_b),
        ]),
        medication_taken: true,
        clinical_status_off: rng.gen_bool(0.78),
        clinical_status_on: true,
        levodopa_taken: true,
        dyskinesia_on_a: rng.gen_bool(0.18),
        dyskinesia_on_b: rng.gen_bool(0.12),
    }
}

fn generate_fog_scores(rng: &mut StdRng) -> FogData {
    let mut items: BTreeMap<String, BTreeMap<String, FogCell>> = BTreeMap::new();
    let mut totals = BTreeMap::from([
        ("a".to_string(), 0_u32),
        ("b".to_string(), 0_u32),
        ("c".to_string(), 0_u32),
        ("d".to_string(), 0_u32),
    ]);
    // A case-level propensity keeps the 48 cells correlated instead of
    // independently sampling unrelated values. The four levels represent
    // absent, mild, moderate, and marked FOG tendency in the worst condition.
    let case_severity = choose_weighted_index(rng, &[34, 35, 23, 8]) as u32;

    for row in 1..=12 {
        let mut row_scores = BTreeMap::new();
        let task_load = match row {
            1..=4 => 0,
            5..=8 => 1,
            _ => 2,
        };
        let situation = (row - 1) % 4;
        let worst = generate_fog_worst_condition(rng, case_severity, task_load, situation);

        // Columns on the form:
        // a = stimulation ON, medication OFF
        // b = stimulation ON, medication ON
        // c = stimulation OFF, medication OFF
        // d = stimulation OFF, medication ON
        // The synthetic model enforces non-worsening treatment effects.
        let stimulation_benefit = fog_treatment_benefit(rng, worst, 70);
        let medication_benefit = fog_treatment_benefit(rng, worst, 62);
        let score_c = worst;
        let score_a = score_c.saturating_sub(stimulation_benefit);
        let score_d = score_c.saturating_sub(medication_benefit);
        let mut score_b = score_a.min(score_d);
        if score_b > 0 && rng.gen_bool(0.24) {
            score_b -= 1;
        }

        for (col, score) in [
            ("a", score_a),
            ("b", score_b),
            ("c", score_c),
            ("d", score_d),
        ] {
            *totals.get_mut(col).expect("missing FOG total column") += score;
            row_scores.insert(
                col.to_string(),
                FogCell {
                    score,
                    mark: if score == 0 {
                        "O".to_string()
                    } else {
                        score.to_string()
                    },
                },
            );
        }

        items.insert(row.to_string(), row_scores);
    }

    FogData {
        items,
        totals,
        max_score: 36,
    }
}

fn generate_fog_worst_condition(
    rng: &mut StdRng,
    case_severity: u32,
    task_load: u32,
    situation: u32,
) -> u32 {
    let weights: &[u32] = match case_severity {
        0 => &[90, 8, 2, 0],
        1 => &[60, 27, 10, 3],
        2 => &[34, 35, 22, 9],
        _ => &[15, 30, 32, 23],
    };
    let mut score = choose_weighted_index(rng, weights) as u32;

    // Carrying tasks, mental dual-tasking, turning, and a doorway are the
    // progressively provocative elements of the 12-item Ziegler protocol.
    let load_probability = match task_load {
        0 => 0.0,
        1 => 0.18,
        _ => 0.36,
    };
    if score < 3 && rng.gen_bool(load_probability) {
        score += 1;
    }
    let situation_probability = match situation {
        0 => 0.03,     // start
        1 | 2 => 0.13, // clockwise / counter-clockwise turn
        _ => 0.20,     // narrow doorway
    };
    if score < 3 && rng.gen_bool(situation_probability) {
        score += 1;
    }
    score
}

fn fog_treatment_benefit(rng: &mut StdRng, score: u32, response_percent: u32) -> u32 {
    if score == 0 || !rng.gen_bool(response_percent as f64 / 100.0) {
        return 0;
    }
    if score >= 2 && rng.gen_bool(0.18) {
        2
    } else {
        1
    }
}

fn dbs_systems() -> Vec<DbsSystem> {
    vec![
        DbsSystem {
            name: "Boston",
            weight: 48,
            program_numbers: &[1, 2, 3, 4],
            polarities: &["C+"],
            contacts: &[
                "E S1-", "E S2-", "E S3-", "E S4-", "E S5-", "E S6-", "E -3", "E -7",
            ],
            contact_suffixes: &["", "", "", " 100%"],
            pulse_widths: &[60],
            frequencies: &[130],
            amplitude_min: 1.0,
            amplitude_max: 3.3,
            circle_stn: true,
        },
        DbsSystem {
            name: "Boston",
            weight: 24,
            program_numbers: &[1, 2, 3, 4],
            polarities: &["C+"],
            contacts: &["E S2-", "E S3-", "E S4-", "E S5-"],
            contact_suffixes: &["", "", " 100%"],
            pulse_widths: &[60, 60, 60, 90],
            frequencies: &[130, 130, 160],
            amplitude_min: 1.0,
            amplitude_max: 2.6,
            circle_stn: true,
        },
        DbsSystem {
            name: "St. Jude",
            weight: 20,
            program_numbers: &[1, 2, 3, 4],
            polarities: &["C+"],
            contacts: &["E -2 (A3,C)", "E -3 (A3,C)", "E -8 (A3,C)", "E -10 (A3,C)"],
            contact_suffixes: &[""],
            pulse_widths: &[60],
            frequencies: &[130],
            amplitude_min: 1.4,
            amplitude_max: 2.5,
            circle_stn: false,
        },
        DbsSystem {
            name: "Medtronic",
            weight: 8,
            program_numbers: &[1, 2, 3],
            polarities: &["C+", "1+"],
            contacts: &["1-", "2-", "3-", "2-"],
            contact_suffixes: &[""],
            pulse_widths: &[60, 90],
            frequencies: &[130, 160, 180],
            amplitude_min: 1.1,
            amplitude_max: 3.2,
            circle_stn: false,
        },
    ]
}

fn handwriting_profiles() -> [HandwritingProfile; 10] {
    [
        HandwritingProfile {
            font: 0,
            size_min: 0.91,
            size_max: 1.00,
        },
        HandwritingProfile {
            font: 5,
            size_min: 0.89,
            size_max: 0.98,
        },
        HandwritingProfile {
            font: 0,
            size_min: 0.88,
            size_max: 0.96,
        },
        HandwritingProfile {
            font: 2,
            size_min: 0.85,
            size_max: 0.94,
        },
        HandwritingProfile {
            font: 0,
            size_min: 0.86,
            size_max: 0.94,
        },
        HandwritingProfile {
            font: 4,
            size_min: 0.82,
            size_max: 0.90,
        },
        HandwritingProfile {
            font: 6,
            size_min: 0.80,
            size_max: 0.88,
        },
        HandwritingProfile {
            font: 5,
            size_min: 0.84,
            size_max: 0.92,
        },
        HandwritingProfile {
            font: 0,
            size_min: 0.88,
            size_max: 0.96,
        },
        HandwritingProfile {
            font: 5,
            size_min: 0.84,
            size_max: 0.92,
        },
    ]
}

fn choose<T: Copy>(rng: &mut StdRng, values: &[T]) -> T {
    values[rng.gen_range(0..values.len())]
}

fn choose_weighted_index(rng: &mut StdRng, weights: &[u32]) -> usize {
    let dist = WeightedIndex::new(weights).expect("invalid weights");
    dist.sample(rng)
}

fn choose_weighted_system<'a>(rng: &mut StdRng, systems: &'a [DbsSystem]) -> &'a DbsSystem {
    let weights: Vec<u32> = systems.iter().map(|system| system.weight).collect();
    &systems[choose_weighted_index(rng, &weights)]
}

fn format_minutes(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

fn round_one(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn round_three(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn format_decimal_comma(value: f64) -> String {
    format!("{:.1}", value).replace('.', ",")
}

fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = month as i32 + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe - 719_468) as i64
}

fn civil_from_days(days: i64) -> SimpleDate {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = y + if month <= 2 { 1 } else { 0 };
    SimpleDate::new(year as i32, month as u32, day as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fog_scores_have_four_conditions_and_consistent_totals() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut saw_nonzero = false;
        let mut patterns = HashSet::new();

        for _ in 0..200 {
            let fog = generate_fog_scores(&mut rng);
            let mut expected = BTreeMap::from([
                ("a".to_string(), 0_u32),
                ("b".to_string(), 0_u32),
                ("c".to_string(), 0_u32),
                ("d".to_string(), 0_u32),
            ]);

            assert_eq!(fog.items.len(), 12);
            assert_eq!(fog.max_score, 36);
            for row in fog.items.values() {
                assert_eq!(row.len(), 4);
                for col in ["a", "b", "c", "d"] {
                    let cell = &row[col];
                    assert!(cell.score <= 3);
                    assert_eq!(
                        cell.mark,
                        if cell.score == 0 {
                            "O".to_string()
                        } else {
                            cell.score.to_string()
                        }
                    );
                    *expected.get_mut(col).unwrap() += cell.score;
                }
                assert!(row["b"].score <= row["a"].score);
                assert!(row["d"].score <= row["c"].score);
                assert!(row["a"].score <= row["c"].score);
                assert!(row["b"].score <= row["d"].score);
            }
            assert_eq!(fog.totals, expected);
            saw_nonzero |= fog.totals.values().any(|total| *total > 0);
            patterns.insert(format!("{:?}", fog.totals));
        }

        assert!(saw_nonzero);
        assert!(patterns.len() > 1);
    }

    #[test]
    fn cognitive_completion_matches_score_presence() {
        let cases = generate_cases(100);
        for case in cases {
            assert_eq!(case.moca_done == "true", case.moca_score != "-");
            assert_eq!(case.mattis_done == "true", case.mattis_score != "-");
        }
    }
}

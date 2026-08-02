use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize)]
struct Questionnaire {
    #[serde(rename = "resourceType")]
    _resource_type: String,
    id: String,
    title: Option<String>,
    #[serde(rename = "status")]
    _status: String,
    item: Vec<QuestionItem>,
}

#[derive(Debug, Deserialize)]
struct QuestionItem {
    #[serde(rename = "linkId")]
    link_id: String,
    #[serde(rename = "text")]
    _text: Option<String>,
    #[serde(rename = "type")]
    qtype: String,
    #[serde(default)]
    #[serde(rename = "answerOption")]
    _answer_option: Vec<AnswerOption>,
    #[serde(default)]
    item: Vec<QuestionItem>,
}

#[derive(Debug, Deserialize)]
struct AnswerOption {
    #[serde(rename = "valueInteger")]
    _value_integer: Option<i64>,
    #[serde(rename = "valueString")]
    _value_string: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct QuestionnaireResponse {
    #[serde(rename = "resourceType")]
    resource_type: String,
    questionnaire: String,
    status: String,
    item: Vec<ResponseItem>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ResponseItem {
    #[serde(rename = "linkId")]
    link_id: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(default)]
    item: Vec<ResponseItem>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(default)]
    answer: Vec<Answer>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Answer {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "valueString")]
    value_string: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "valueInteger")]
    value_integer: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "valueBoolean")]
    value_boolean: Option<bool>,
}

fn generate_boolean(link_id: &str, rng: &mut StdRng) -> Answer {
    let condition = link_id.chars().last().unwrap_or('b');
    let probability = match condition {
        'a' => 0.30, // stimulation ON, medication OFF
        'b' => 0.18, // stimulation ON, medication ON
        'c' => 0.58, // stimulation OFF, medication OFF
        'd' => 0.38, // stimulation OFF, medication ON
        _ => 0.35,
    };

    Answer {
        value_string: None,
        value_integer: None,
        value_boolean: Some(rng.gen_bool(probability)),
    }
}

fn generate_response_item(q: &QuestionItem, rng: &mut StdRng) -> ResponseItem {
    if q.qtype == "group" {
        let nested = q
            .item
            .iter()
            .map(|child| generate_response_item(child, rng))
            .collect();

        ResponseItem {
            link_id: q.link_id.clone(),
            item: nested,
            answer: vec![],
        }
    } else {
        ResponseItem {
            link_id: q.link_id.clone(),
            item: vec![],
            answer: vec![generate_boolean(&q.link_id, rng)],
        }
    }
}

fn generate_questionnaire_response(q: &Questionnaire, case_number: u64) -> QuestionnaireResponse {
    let mut rng = StdRng::seed_from_u64(case_number * 137);
    let items = q
        .item
        .iter()
        .map(|item| generate_response_item(item, &mut rng))
        .collect();

    QuestionnaireResponse {
        resource_type: "QuestionnaireResponse".to_string(),
        questionnaire: q.id.clone(),
        status: "completed".to_string(),
        item: items,
    }
}

fn main() {
    let q_path = format!(
        "{}/questionnaires/fog_questionnaire.json",
        env!("CARGO_MANIFEST_DIR")
    );

    println!("Loading: {}", q_path);
    let data = fs::read_to_string(&q_path).expect("Failed to read questionnaire");
    let questionnaire: Questionnaire = serde_json::from_str(&data).expect("Invalid JSON");

    if let Some(title) = &questionnaire.title {
        println!("Questionnaire: {}", title);
    }

    let dataset_dir = format!("{}/dataset", env!("CARGO_MANIFEST_DIR"));
    if !Path::new(&dataset_dir).exists() {
        fs::create_dir(&dataset_dir).expect("Failed to create dataset dir");
    }

    let num_cases = 100;
    for case_number in 1..=num_cases {
        let response = generate_questionnaire_response(&questionnaire, case_number);
        let json_file = format!("{}/case_{:03}.json", dataset_dir, case_number);
        let json_content = serde_json::to_string_pretty(&response).expect("Serialize failed");
        fs::write(&json_file, json_content).expect("Write failed");
    }

    println!("Generated {} FOG JSON cases in dataset/", num_cases);
}

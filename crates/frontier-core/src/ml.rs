use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatasetId {
    Classification,
    Regression,
    Forecast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModelId {
    Linear,
    Stump,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub id: usize,
    pub features: Vec<f64>,
    pub target: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dataset {
    pub id: DatasetId,
    pub name: String,
    pub features: Vec<String>,
    pub target: String,
    pub description: String,
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DatasetSplit {
    pub train: Vec<Row>,
    pub test: Vec<Row>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ClassificationMetrics {
    pub accuracy: f64,
    pub precision: f64,
    pub recall: f64,
    pub f1: f64,
    pub tp: f64,
    pub tn: f64,
    pub fp: f64,
    pub fn_: f64,
}

// Rename `fn_` to `fn` on the wire so JSON matches TS exactly.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ClassificationMetricsJson {
    pub accuracy: f64,
    pub precision: f64,
    pub recall: f64,
    pub f1: f64,
    pub tp: f64,
    pub tn: f64,
    pub fp: f64,
    #[serde(rename = "fn")]
    pub fn_count: f64,
}

impl From<ClassificationMetrics> for ClassificationMetricsJson {
    fn from(m: ClassificationMetrics) -> Self {
        Self {
            accuracy: m.accuracy,
            precision: m.precision,
            recall: m.recall,
            f1: m.f1,
            tp: m.tp,
            tn: m.tn,
            fp: m.fp,
            fn_count: m.fn_,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RegressionMetrics {
    pub mae: f64,
    pub rmse: f64,
    pub r2: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExperimentResult {
    pub dataset: Dataset,
    pub model: ModelId,
    pub train_ids: Vec<usize>,
    pub test_ids: Vec<usize>,
    pub actual: Vec<f64>,
    pub predicted: Vec<f64>,
    pub baseline: Vec<f64>,
    pub metrics: BTreeMap<String, f64>,
    pub baseline_metrics: BTreeMap<String, f64>,
    pub weights: Vec<f64>,
    pub fit_ms: f64,
    pub baseline_name: String,
}

pub fn make_dataset(id: DatasetId) -> Dataset {
    let mut seed: u32 = 47;
    let mut next_rand = || -> f64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed as f64) / 4294967296.0
    };

    let rows: Vec<Row> = (0..180)
        .map(|i| {
            let x = next_rand();
            let z = next_rand();
            let noise = (next_rand() - 0.5) * 0.3;
            match id {
                DatasetId::Classification => Row {
                    id: i,
                    features: vec![x, z],
                    target: if x * 0.8 + z * 0.6 + noise > 0.72 {
                        1.0
                    } else {
                        0.0
                    },
                },
                DatasetId::Regression => Row {
                    id: i,
                    features: vec![x * 100.0, z * 30.0],
                    target: 70.0 + x * 12.0 + z * 3.0 + noise * 5.0,
                },
                DatasetId::Forecast => {
                    let phase = (i as f64) * std::f64::consts::PI * 2.0 / 7.0;
                    Row {
                        id: i,
                        features: vec![i as f64, phase.sin(), phase.cos()],
                        target: 100.0 + (i as f64) * 0.7 + 15.0 * phase.sin() + noise * 20.0,
                    }
                }
            }
        })
        .collect();

    let (name, features, target) = match id {
        DatasetId::Classification => (
            "Sensor alert classification",
            vec!["vibration (normalised)", "temperature (normalised)"],
            "alert (0/1)",
        ),
        DatasetId::Regression => (
            "Synthetic lap-time regression",
            vec!["fuel load (kg)", "tyre age (laps)"],
            "lap time (seconds)",
        ),
        DatasetId::Forecast => (
            "Daily demand forecasting",
            vec!["day index", "weekly sine", "weekly cosine"],
            "demand (units)",
        ),
    };

    Dataset {
        id,
        name: name.to_string(),
        features: features.into_iter().map(str::to_string).collect(),
        target: target.to_string(),
        description:
            "180 deterministic synthetic rows, seed 47. Educational data; no production or personal records."
                .to_string(),
        rows,
    }
}

pub fn split_dataset(dataset: &Dataset) -> DatasetSplit {
    if dataset.id == DatasetId::Forecast {
        return DatasetSplit {
            train: dataset.rows[..144].to_vec(),
            test: dataset.rows[144..].to_vec(),
        };
    }

    let mut shuffled = dataset.rows.clone();
    let mut seed: u32 = 81;
    for i in (1..shuffled.len()).rev() {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let j = (seed as usize) % (i + 1);
        shuffled.swap(i, j);
    }

    DatasetSplit {
        train: shuffled[..144].to_vec(),
        test: shuffled[144..].to_vec(),
    }
}

pub fn classification_metrics(actual: &[f64], pred: &[f64]) -> ClassificationMetricsJson {
    let (mut tp, mut tn, mut fp, mut fn_count) = (0.0, 0.0, 0.0, 0.0);
    for (y, p) in actual.iter().zip(pred.iter()) {
        if *y == 1.0 {
            if *p == 1.0 {
                tp += 1.0;
            } else {
                fn_count += 1.0;
            }
        } else if *p == 1.0 {
            fp += 1.0;
        } else {
            tn += 1.0;
        }
    }
    let prec_den = if tp + fp == 0.0 { 1.0 } else { tp + fp };
    let rec_den = if tp + fn_count == 0.0 {
        1.0
    } else {
        tp + fn_count
    };
    let precision = tp / prec_den;
    let recall = tp / rec_den;
    let f1_den = if precision + recall == 0.0 {
        1.0
    } else {
        precision + recall
    };
    let len = if actual.is_empty() {
        1.0
    } else {
        actual.len() as f64
    };

    ClassificationMetricsJson {
        accuracy: (tp + tn) / len,
        precision,
        recall,
        f1: 2.0 * precision * recall / f1_den,
        tp,
        tn,
        fp,
        fn_count,
    }
}

pub fn regression_metrics(actual: &[f64], pred: &[f64]) -> RegressionMetrics {
    if actual.is_empty() {
        return RegressionMetrics {
            mae: 0.0,
            rmse: 0.0,
            r2: 0.0,
        };
    }
    let n = actual.len() as f64;
    let mean = actual.iter().sum::<f64>() / n;
    let sse: f64 = actual
        .iter()
        .zip(pred.iter())
        .map(|(y, p)| (y - p).powi(2))
        .sum();
    let total: f64 = actual.iter().map(|y| (y - mean).powi(2)).sum();
    let mae = actual
        .iter()
        .zip(pred.iter())
        .map(|(y, p)| (y - p).abs())
        .sum::<f64>()
        / n;
    let r2 = if total == 0.0 {
        if sse == 0.0 { 1.0 } else { 0.0 }
    } else {
        1.0 - sse / total
    };
    RegressionMetrics {
        mae,
        rmse: (sse / n).sqrt(),
        r2,
    }
}

fn class_metrics_map(m: ClassificationMetricsJson) -> BTreeMap<String, f64> {
    let mut map = BTreeMap::new();
    map.insert("accuracy".to_string(), m.accuracy);
    map.insert("precision".to_string(), m.precision);
    map.insert("recall".to_string(), m.recall);
    map.insert("f1".to_string(), m.f1);
    map.insert("tp".to_string(), m.tp);
    map.insert("tn".to_string(), m.tn);
    map.insert("fp".to_string(), m.fp);
    map.insert("fn".to_string(), m.fn_count);
    map
}

fn reg_metrics_map(m: RegressionMetrics) -> BTreeMap<String, f64> {
    let mut map = BTreeMap::new();
    map.insert("mae".to_string(), m.mae);
    map.insert("rmse".to_string(), m.rmse);
    map.insert("r2".to_string(), m.r2);
    map
}

pub fn run_experiment(
    id: DatasetId,
    model: ModelId,
    iterations: usize,
    regularisation: f64,
) -> Result<ExperimentResult, String> {
    if id != DatasetId::Classification && model == ModelId::Stump {
        return Err("Decision stump is available only for classification".to_string());
    }

    let dataset = make_dataset(id);
    let DatasetSplit { train, test } = split_dataset(&dataset);
    let classification = id == DatasetId::Classification;
    let n = train.len();
    let k = train[0].features.len();
    let n_f = n as f64;

    let means: Vec<f64> = (0..k)
        .map(|j| train.iter().map(|r| r.features[j]).sum::<f64>() / n_f)
        .collect();
    let scales: Vec<f64> = means
        .iter()
        .enumerate()
        .map(|(j, &m)| {
            let s = (train
                .iter()
                .map(|r| (r.features[j] - m).powi(2))
                .sum::<f64>()
                / n_f)
                .sqrt();
            if s == 0.0 { 1.0 } else { s }
        })
        .collect();

    let transform = |r: &Row| -> Vec<f64> {
        let mut row = Vec::with_capacity(k + 1);
        row.push(1.0);
        for j in 0..k {
            row.push((r.features[j] - means[j]) / scales[j]);
        }
        row
    };

    let train_y: Vec<f64> = train.iter().map(|r| r.target).collect();
    let mean_y = train_y.iter().sum::<f64>() / n_f;
    let scale_y = if classification {
        1.0
    } else {
        let s = (train_y.iter().map(|&v| (v - mean_y).powi(2)).sum::<f64>() / n_f).sqrt();
        if s == 0.0 { 1.0 } else { s }
    };

    let mut weights = vec![0.0; k + 1];
    let predicted: Vec<f64> = if model == ModelId::Stump {
        let mut best = (usize::MAX, 0usize, 0.0f64, 0.0f64, 1.0f64);
        for j in 0..k {
            for row in &train {
                let threshold = row.features[j];
                let left: Vec<&Row> = train
                    .iter()
                    .filter(|r| r.features[j] <= threshold)
                    .collect();
                let right: Vec<&Row> = train.iter().filter(|r| r.features[j] > threshold).collect();
                if left.is_empty() || right.is_empty() {
                    continue;
                }
                let majority = |rs: &[&Row]| -> f64 {
                    if rs.iter().map(|r| r.target).sum::<f64>() >= (rs.len() as f64) / 2.0 {
                        1.0
                    } else {
                        0.0
                    }
                };
                let l = majority(&left);
                let r = majority(&right);
                let loss = left.iter().filter(|v| v.target != l).count()
                    + right.iter().filter(|v| v.target != r).count();
                if loss < best.0 {
                    best = (loss, j, threshold, l, r);
                }
            }
        }
        weights[best.1 + 1] = 1.0;
        test.iter()
            .map(|r| {
                if r.features[best.1] <= best.2 {
                    best.3
                } else {
                    best.4
                }
            })
            .collect()
    } else {
        let x: Vec<Vec<f64>> = train.iter().map(transform).collect();
        let y: Vec<f64> = train
            .iter()
            .map(|r| {
                if classification {
                    r.target
                } else {
                    (r.target - mean_y) / scale_y
                }
            })
            .collect();
        let epochs = iterations.clamp(10, 2000);
        let reg = regularisation.max(0.0);

        for _ in 0..epochs {
            let mut grad = vec![0.0; k + 1];
            for (row, &yi) in x.iter().zip(y.iter()) {
                let score: f64 = row.iter().zip(weights.iter()).map(|(v, w)| v * w).sum();
                let estimate = if classification {
                    1.0 / (1.0 + (-score.clamp(-30.0, 30.0)).exp())
                } else {
                    score
                };
                for (j, &v) in row.iter().enumerate() {
                    grad[j] += (estimate - yi) * v / n_f;
                }
            }
            for j in 0..=k {
                let reg_term = if j > 0 { reg * weights[j] } else { 0.0 };
                weights[j] -= 0.15 * (grad[j] + reg_term);
            }
        }

        test.iter()
            .map(|r| {
                let score: f64 = transform(r)
                    .iter()
                    .zip(weights.iter())
                    .map(|(v, w)| v * w)
                    .sum();
                if classification {
                    if score >= 0.0 { 1.0 } else { 0.0 }
                } else {
                    score * scale_y + mean_y
                }
            })
            .collect()
    };

    let actual: Vec<f64> = test.iter().map(|r| r.target).collect();
    let baseline: Vec<f64> = test
        .iter()
        .map(|r| {
            if id == DatasetId::Forecast {
                train[137 + (r.id - 144) % 7].target
            } else if classification {
                if mean_y >= 0.5 { 1.0 } else { 0.0 }
            } else {
                mean_y
            }
        })
        .collect();

    let (metrics, baseline_metrics) = if classification {
        (
            class_metrics_map(classification_metrics(&actual, &predicted)),
            class_metrics_map(classification_metrics(&actual, &baseline)),
        )
    } else {
        (
            reg_metrics_map(regression_metrics(&actual, &predicted)),
            reg_metrics_map(regression_metrics(&actual, &baseline)),
        )
    };

    let baseline_name = match id {
        DatasetId::Forecast => "Last training week repeated (fixed-origin seasonal naive)",
        DatasetId::Classification => "Training-set majority class",
        DatasetId::Regression => "Training-set mean",
    };

    Ok(ExperimentResult {
        dataset,
        model,
        train_ids: train.iter().map(|r| r.id).collect(),
        test_ids: test.iter().map(|r| r.id).collect(),
        actual,
        predicted,
        baseline,
        metrics,
        baseline_metrics,
        weights,
        fit_ms: 0.1,
        baseline_name: baseline_name.to_string(),
    })
}

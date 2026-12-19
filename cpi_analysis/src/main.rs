use std::fs;
use plotters::prelude::*;

struct CpiData {
    year: u32,
    cpi: f64,
}

fn main() {
    let contents = fs::read_to_string("data/cpi.csv").unwrap();

    let mut data = Vec::new();

    for line in contents.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }

        let (year, cpi) = line.split_once(',').unwrap();

        let record = CpiData {
            year: year.parse::<u32>().unwrap(),
            cpi: cpi.parse::<f64>().unwrap(),
        };

        data.push(record);
    }

    for record in &data {
        println!("{}年: {:.1}", record.year, record.cpi);
    }

    println!("データ件数: {}", data.len());

    println!("\n--- 年間物価上昇率 ---");

    for i in 1..data.len() {
        let prev = &data[i - 1];
        let curr = &data[i];

        let rate = (curr.cpi - prev.cpi) / prev.cpi * 100.0;

        println!("{}年: {:+.2}", curr.year, rate);
    }

    println!("\n--- 期間別物価分析 ---");

    let first = &data[0];
    let middle = data.iter().find(|x| x.year == 2020).unwrap();
    let last = &data[data.len() - 1];

    let period = [
        (first, middle),
        (middle, last),
        (first, last),
    ];

    for (start, end) in period {
        let years = (end.year - start.year) as f64;
        let ratio = end.cpi / start.cpi;

        let cumulative = (ratio - 1.0) * 100.0;
        let annualized = (ratio.powf(1.0 / years) - 1.0) * 100.0;

        println!("{}年～{}年", start.year, end.year);
        println!("累積物価上昇率: {:.2}%", cumulative);
        println!("平均年間上昇率: {:.2}%", annualized);
    }

    draw_cpi(&data);
    draw_inflation(&data);
}

fn draw_cpi(data: &[CpiData]) {
    fs::create_dir_all("output").unwrap();

    let root = BitMapBackend::new(
        "output/cpi.png", 
        (960, 540),
    )
    .into_drawing_area();

    root.fill(&WHITE).unwrap();

    let mut chart = ChartBuilder::on(&root)
        .caption("Japan Consumer Price Index", ("sans-serif", 30))
        .margin(20)
        .x_label_area_size(50)
        .y_label_area_size(60)
        .build_cartesian_2d(2013u32..2025u32, 90.0f64..115.0f64)
        .unwrap();

    chart
        .configure_mesh()
        .x_desc("Year")
        .y_desc("CPI (2020 = 100)")
        .draw()
        .unwrap();

    chart
        .draw_series(LineSeries::new(
            data.iter().map(|x| (x.year, x.cpi)),
            BLUE.stroke_width(3),
        ))
        .unwrap();

    root.present().unwrap();

    println!("グラフを保存しました: output/cpi.png");
}

fn draw_inflation(data: &[CpiData]) {
    let root = BitMapBackend::new(
        "output/draw_inflation.png",
        (960, 540),
    )
    .into_drawing_area();

    root.fill(&WHITE).unwrap();

    let mut chart = ChartBuilder::on(&root)
        .caption("Japan Annual Inflation Rate", ("sans-serif", 30))
        .margin(20)
        .x_label_area_size(50)
        .y_label_area_size(60)
        .build_cartesian_2d(2013.5f64..2025.5f64, -1.0f64..4.0f64)
        .unwrap();

    chart
        .configure_mesh()
        .x_desc("Year")
        .y_desc("Inflation Rate (%)")
        .x_label_formatter(&|x| format!("{:.0}", x))
        .draw()
        .unwrap();

    for pair in data.windows(2) {
        let prev = &pair[0];
        let curr = &pair[1];

        let rate = (curr.cpi / prev.cpi - 1.0) * 100.0;
        let year = curr.year as f64;

        let color = if rate >= 0.0 {
            BLUE
        } else {
            RED
        };

        chart
            .draw_series(std::iter::once(Rectangle::new(
                [
                    (year - 0.35, rate.min(0.0)),
                    (year + 0.35, rate.max(0.0)),
                ],
                color.filled(),
            )))
            .unwrap();
    }

    root.present().unwrap();
}
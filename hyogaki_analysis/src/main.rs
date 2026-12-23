use std::fs;
use std::collections::HashMap;

fn main() {
    let dir = fs::read_dir("hyogaki_analysis/data/raw").unwrap();
    let mut sum_count = 0;
    let mut populations: HashMap<String, (u64, u64)> = HashMap::new();

    for entry in dir {
        let entry = entry.unwrap();
        let path = entry.path();
        let contents = fs::read_to_string(&path).unwrap();
        let count = contents.lines().skip(1).count();//skip(1)はヘッダーの除外
        let file_name = path.file_name().unwrap().to_str().unwrap();

        println!("{file_name}: {count}");

        sum_count += count;
        
        let mut lines = contents.lines();
        let first_line = lines.next().unwrap();

        println!("{first_line}");

        let mut reader= csv::Reader::from_path(&path).unwrap();
        // let columns = [3, 5, 7, 9, 11, 13, 19];
        let ages = ["30～34歳", "35～39歳", "40～44歳", "45～49歳", "50～54歳", "55～59歳"];

        for record in reader.records() {
            let record = record.unwrap();

            let gender = record.get(3).unwrap();
            let age = record.get(7).unwrap();
            let married = record.get(5).unwrap();
            let employment = record.get(9).unwrap();
            let income = record.get(11).unwrap();
            let education = record.get(13).unwrap();

            if ages.contains(&age) {
                if gender == "男" && married == "総数" && income == "総数" && education == "総数" {
                    let population: u64 = record.get(19).unwrap().parse().unwrap();

                    match employment {
                        "総数" => {
                            // println!("有業者総数: {}人", population);
                        }
                        "うち雇用者" => {
                            // println!("雇用者数: {}人", population);
                        }
                        "うち正規の職員・従業員" => {
                            println!("{}の正規雇用者数: {}人", &age, population);
                            let entry = populations.entry(age.to_string()).or_insert((0, 0));
                            entry.0 = population;
                        }
                        "うち非正規の職員・従業員" => {
                            println!("{}の非正規雇用者数: {}人", &age, population);
                            let entry = populations.entry(age.to_string()).or_insert((0, 0));
                            entry.1 = population;
                        }
                        "うち契約社員" => {
                            // println!("契約社員数: {}人", population);
                        }
                        _ => (),
                    }
                }
            }

            // for i in columns {
            //     let cell = record.get(i).unwrap();
            //     // print!("{cell}\t");
            // }
        }
    }

    for (age, &(regular, non_regular)) in &populations {
        let non_regular_rate = non_regular as f64 / (non_regular + regular) as f64;
        println!("{}の非正規雇用率: {:.2}%", age,  non_regular_rate * 100.0);
    }

    println!("合計データ行数: {sum_count}");
}
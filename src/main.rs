use trpl::{Html, Either};
// use std::future::Future;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    trpl::run(async {

        let title_fut_1 = page_title(&args[1]);
        let title_fut_2 = page_title(&args[2]);

        let (url, maybe_title) = 
            match trpl::race(title_fut_1, title_fut_2).await {
                Either::Left(left) => left,
                Either::Right(right) => right,
            };
    

        println!("\n{url} returned first");

        match maybe_title {
            Some(title) => println!("Its page title was: '{title}'"),
            None => println!("it had no title"),
        }
    })
}

// THEY DO THE SAME
async fn page_title(url: &str) -> (&str, Option<String>) {
    // let response = trpl::get(url).await;
    let resposne_text = trpl::get(url).await.text().await;
    let title = Html::parse(&resposne_text)
        .select_first("title")
        .map(|title| title.inner_html());

    (url, title)
}

// THEY DO THE SAME
// fn page_title(url: &str) -> impl Future<Output = Option<String>> {
//     async move {
//         let text = trpl::get(url).await.text().await;
//         Html::parse(&text)
//             .select_first("title")
//             .map(|title| title.inner_html())
//     }
// }

use axum::Router;
use ergo_lib::wallet::box_selector::BoxSelectorError;

use crate::node_interface::node_api::NodeApi;
use crate::oracle_config::BASE_FEE;

#[test]
fn test_address_without_boxes() {
    // a node that answers every request with an empty list
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let node_url = {
        let _guard = runtime.enter();
        let server = axum::Server::bind(&([127, 0, 0, 1], 0).into()).serve(
            Router::new()
                .fallback(|| async { "[]" })
                .into_make_service(),
        );
        let url = format!("http://{}", server.local_addr());
        runtime.spawn(server);
        url.parse().unwrap()
    };
    let node_api = NodeApi::new(&node_url);
    let address = "9iHyKxXs2ZNLMp9N9gbUT9V8gTbsV7HED1C1VhttMfBUMPDyF7r".to_string();

    assert!(matches!(
        node_api.get_unspent_boxes_by_address(&address, *BASE_FEE, vec![]),
        Err(BoxSelectorError::NotEnoughCoins(_))
    ));
    assert!(matches!(
        node_api.get_unspent_boxes_by_address_with_token_filter_option(
            &address,
            *BASE_FEE,
            vec![],
            vec![]
        ),
        Err(BoxSelectorError::NotEnoughCoins(_))
    ));
}

use super::{
    aggregator::{source, Source},
    assets_exchange_rate::{convert_rate, AssetsExchangeRate, Btc, NanoErg},
    bitpanda, coingecko, coinpaprika, DataPointSourceError,
};

pub fn nanoerg_btc_sources() -> Vec<Source<Btc, NanoErg>> {
    vec![
        source("coingecko", coingecko::get_btc_nanoerg()),
        source("coinpaprika", get_btc_nanoerg_coinpaprika()),
        source("bitpanda", get_btc_nanoerg_bitpanda()),
    ]
}

// Calculate ERG/BTC through ERG/USD and USD/BTC
async fn get_btc_nanoerg_coinpaprika(
) -> Result<AssetsExchangeRate<Btc, NanoErg>, DataPointSourceError> {
    Ok(convert_rate(
        coinpaprika::get_usd_nanoerg().await?,
        coinpaprika::get_btc_usd().await?,
    ))
}

async fn get_btc_nanoerg_bitpanda() -> Result<AssetsExchangeRate<Btc, NanoErg>, DataPointSourceError>
{
    Ok(convert_rate(
        bitpanda::get_usd_nanoerg().await?,
        bitpanda::get_btc_usd().await?,
    ))
}

#[cfg(test)]
mod test {
    use super::bitpanda;
    use super::coingecko;
    use super::convert_rate;
    use super::get_btc_nanoerg_bitpanda;
    use super::get_btc_nanoerg_coinpaprika;

    #[test]
    fn test_btc_nanoerg_bitpanda_uses_bitpanda_prices() {
        let expected = convert_rate(
            tokio_test::block_on(bitpanda::get_usd_nanoerg()).unwrap(),
            tokio_test::block_on(bitpanda::get_btc_usd()).unwrap(),
        );
        let rate = tokio_test::block_on(get_btc_nanoerg_bitpanda()).unwrap();
        assert_eq!(rate.rate, expected.rate);
    }

    #[test]
    fn test_btc_nanoerg_combined() {
        let combined = tokio_test::block_on(get_btc_nanoerg_coinpaprika()).unwrap();
        let coingecko = tokio_test::block_on(coingecko::get_btc_nanoerg()).unwrap();
        let bitpanda = tokio_test::block_on(get_btc_nanoerg_bitpanda()).unwrap();
        let deviation_from_coingecko = (combined.rate - coingecko.rate).abs() / coingecko.rate;
        assert!(
            deviation_from_coingecko < 0.05,
            "up to 5% deviation is allowed"
        );
        let bitpanda_deviation_from_coingecko =
            (bitpanda.rate - coingecko.rate).abs() / coingecko.rate;
        assert!(
            bitpanda_deviation_from_coingecko < 0.05,
            "up to 5% deviation is allowed"
        );
        let deviation_from_bitpanda = (bitpanda.rate - combined.rate).abs() / combined.rate;
        assert!(
            deviation_from_bitpanda < 0.05,
            "up to 5% deviation is allowed"
        );
    }
}

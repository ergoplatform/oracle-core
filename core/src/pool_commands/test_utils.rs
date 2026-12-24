//! This module contains common code used for testing the various commands
use std::convert::TryFrom;
use std::convert::TryInto;
use std::option::Option;

use ergo_lib::chain::transaction::unsigned::UnsignedTransaction;
use ergo_lib::chain::transaction::TxId;
use ergo_lib::ergo_chain_types::Digest32;
use ergo_lib::ergo_chain_types::EcPoint;
use ergo_lib::ergotree_ir::chain::ergo_box::box_value::BoxValue;
use ergo_lib::ergotree_ir::chain::ergo_box::BoxTokens;
use ergo_lib::ergotree_ir::chain::ergo_box::ErgoBox;
use ergo_lib::ergotree_ir::chain::ergo_box::NonMandatoryRegisterId;
use ergo_lib::ergotree_ir::chain::ergo_box::NonMandatoryRegisters;
use ergo_lib::ergotree_ir::chain::token::Token;
use ergo_lib::ergotree_ir::ergo_tree::ErgoTree;
use ergo_lib::ergotree_ir::mir::constant::Constant;
use ergo_lib::ergotree_ir::mir::expr::Expr;
use ergo_lib::ergotree_ir::serialization::SigmaSerializable;
use ergo_lib::ergotree_ir::sigma_protocol::sigma_boolean::ProveDlog;
use sigma_test_util::force_any_val;

use crate::box_kind::BallotBoxWrapper;
use crate::box_kind::BuybackBoxWrapper;
use crate::box_kind::OracleBoxWrapper;
use crate::box_kind::OracleBoxWrapperInputs;
use crate::box_kind::PoolBoxWrapper;
use crate::box_kind::PoolBoxWrapperInputs;
use crate::box_kind::UpdateBoxWrapper;
use crate::box_kind::VoteBallotBoxWrapper;
use crate::contracts::oracle::OracleContract;
use crate::contracts::oracle::OracleContractError;
use crate::contracts::oracle::OracleContractInputs;
use crate::contracts::oracle::OracleContractParameters;
use crate::contracts::pool::PoolContract;
use crate::contracts::pool::PoolContractInputs;
use crate::contracts::pool::PoolContractParameters;
use crate::oracle_state::BuybackBoxSource;
use crate::oracle_state::LocalBallotBoxSource;
use crate::oracle_state::UpdateBoxSource;
use crate::oracle_state::VoteBallotBoxesSource;
use crate::oracle_state::{DataSourceError, LocalDatapointBoxSource, PoolBoxSource};
use crate::oracle_types::EpochCounter;
use crate::pool_config::TokenIds;
use crate::spec_token::BallotTokenId;
use crate::spec_token::OracleTokenId;
use crate::spec_token::PoolTokenId;
use crate::spec_token::RefreshTokenId;
use crate::spec_token::RewardTokenId;
use crate::spec_token::TokenIdKind;
use crate::spec_token::UpdateTokenId;

use super::*;

#[derive(Clone)]
pub(crate) struct PoolBoxMock {
    pub pool_box: PoolBoxWrapper,
}

impl PoolBoxSource for PoolBoxMock {
    fn get_pool_box(&self) -> std::result::Result<PoolBoxWrapper, DataSourceError> {
        Ok(self.pool_box.clone())
    }
}

#[derive(Clone)]
pub(crate) struct OracleBoxMock {
    pub oracle_box: OracleBoxWrapper,
}

impl LocalDatapointBoxSource for OracleBoxMock {
    fn get_local_oracle_datapoint_box(
        &self,
    ) -> std::result::Result<Option<OracleBoxWrapper>, DataSourceError> {
        Ok(Some(self.oracle_box.clone()))
    }
}

#[derive(Clone)]
pub(crate) struct BallotBoxMock {
    pub ballot_box: BallotBoxWrapper,
}

impl LocalBallotBoxSource for BallotBoxMock {
    fn get_ballot_box(&self) -> std::result::Result<Option<BallotBoxWrapper>, DataSourceError> {
        Ok(Some(self.ballot_box.clone()))
    }
}

pub struct BallotBoxesMock {
    pub ballot_boxes: Vec<VoteBallotBoxWrapper>,
}

impl VoteBallotBoxesSource for BallotBoxesMock {
    fn get_ballot_boxes(&self) -> std::result::Result<Vec<VoteBallotBoxWrapper>, DataSourceError> {
        Ok(self.ballot_boxes.clone())
    }
}

pub(crate) struct UpdateBoxMock {
    pub update_box: UpdateBoxWrapper,
}

impl UpdateBoxSource for UpdateBoxMock {
    fn get_update_box(&self) -> crate::oracle_state::Result<crate::box_kind::UpdateBoxWrapper> {
        Ok(self.update_box.clone())
    }
}

pub(crate) struct BuybackBoxSourceMock {
    pub buyback_box: BuybackBoxWrapper,
}
impl BuybackBoxSource for BuybackBoxSourceMock {
    fn get_buyback_box(
        &self,
    ) -> crate::oracle_state::Result<Option<crate::box_kind::BuybackBoxWrapper>> {
        Ok(Some(self.buyback_box.clone()))
    }
}

pub(crate) fn make_pool_box(
    datapoint: i64,
    epoch_counter: EpochCounter,
    value: BoxValue,
    creation_height: BlockHeight,
    pool_contract_parameters: &PoolContractParameters,
    token_ids: &TokenIds,
) -> PoolBoxWrapper {
    let pool_contract_inputs = PoolContractInputs::build_with(
        pool_contract_parameters.clone(),
        token_ids.refresh_nft_token_id.clone(),
        token_ids.update_nft_token_id.clone(),
    )
    .unwrap();
    let pool_box_wrapper_inputs = PoolBoxWrapperInputs {
        contract_inputs: pool_contract_inputs.clone(),
        pool_nft_token_id: token_ids.pool_nft_token_id.clone(),
        reward_token_id: token_ids.reward_token_id.clone(),
    };
    let tokens = vec![
        Token::from((
            token_ids.pool_nft_token_id.token_id(),
            1u64.try_into().unwrap(),
        )),
        Token::from((
            token_ids.reward_token_id.token_id(),
            100u64.try_into().unwrap(),
        )),
    ]
    .try_into()
    .unwrap();
    PoolBoxWrapper::new(
        ErgoBox::new(
            value,
            PoolContract::build_with(&pool_contract_inputs)
                .unwrap()
                .ergo_tree(),
            Some(tokens),
            NonMandatoryRegisters::new(
                vec![
                    (NonMandatoryRegisterId::R4, Constant::from(datapoint)),
                    (
                        NonMandatoryRegisterId::R5,
                        Constant::from(epoch_counter.0 as i32),
                    ),
                ]
                .into_iter()
                .collect(),
            )
            .unwrap(),
            creation_height.0,
            force_any_val::<TxId>(),
            0,
        )
        .unwrap(),
        &pool_box_wrapper_inputs,
    )
    .unwrap()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn make_datapoint_box(
    pub_key: EcPoint,
    datapoint: i64,
    epoch_counter: EpochCounter,
    token_ids: &TokenIds,
    value: BoxValue,
    creation_height: BlockHeight,
    reward_token_amount: u64,
) -> ErgoBox {
    let tokens = vec![
        Token::from((
            token_ids.oracle_token_id.token_id(),
            1u64.try_into().unwrap(),
        )),
        Token::from((
            token_ids.reward_token_id.token_id(),
            reward_token_amount.try_into().unwrap(),
        )),
    ]
    .try_into()
    .unwrap();
    let parameters = OracleContractParameters::default();
    let oracle_contract_inputs =
        OracleContractInputs::build_with(parameters, token_ids.pool_nft_token_id.clone()).unwrap();
    ErgoBox::new(
        value,
        OracleContract::checked_load(&oracle_contract_inputs)
            .unwrap()
            .ergo_tree(),
        Some(tokens),
        NonMandatoryRegisters::new(
            vec![
                (NonMandatoryRegisterId::R4, Constant::from(pub_key)),
                (
                    NonMandatoryRegisterId::R5,
                    Constant::from(epoch_counter.0 as i32),
                ),
                (NonMandatoryRegisterId::R6, Constant::from(datapoint)),
            ]
            .into_iter()
            .collect(),
        )
        .unwrap(),
        creation_height.0,
        force_any_val::<TxId>(),
        0,
    )
    .unwrap()
}

pub(crate) fn make_wallet_unspent_box(
    pub_key: ProveDlog,
    value: BoxValue,
    tokens: Option<BoxTokens>,
) -> ErgoBox {
    let c: Constant = pub_key.into();
    let expr: Expr = c.into();
    ErgoBox::new(
        value,
        ErgoTree::try_from(expr).unwrap(),
        tokens,
        NonMandatoryRegisters::empty(),
        1,
        force_any_val::<TxId>(),
        0,
    )
    .unwrap()
}

/// Returns the box with the buyback contract that is used on mainnet and the token ids of the test pool.
/// The tree is from the box 3307040bc2c48186bd0483a27c286dbee782d7643793832ce82b98193939cb1e.
pub(crate) fn with_buyback_contract(b: ErgoBox, token_ids: &TokenIds) -> ErgoBox {
    let ergo_tree_bytes = base16::decode("10250400040004020402040204000e20d1c9e20657b4e37de3cd279a994266db34b18e6e786371832ad014fd46583198040404000400040004020e207ba2a85fdb302a181578b1f64cb4a533d89b3f8de4159efece75da41041537f90500040405c80105d20104000402040404040402040004000400040204000e203c45f29a5165b030fdb5eaf5d81f8108f9d8f507b31487dd51f4ae08fe07cf4a0400040204020502043c04000e206183680b1c4caaf8ede8c60dc5128e38417bc5b656321388b22baa43a9d150c201000404d801d601e4e30004959372017300d808d602b2a4730100d603db63087202d604b2a5730200d605db63087204d606db6308a7d607998cb27205730300028cb2720673040002d60899c1a7c17204d609c17202d1ededed938cb27203730500017306afb4a57307b1a5d9010a6393b1db6308720a7308eded938cb27205730900018cb27206730a0001938cb27205730b0001730c93c27204c2a7eded917207730d9072089c9d9c9d72098cb27203730e00027207730f73109399c1b2a573110072097208959372017312d801d602b2a5731300d1eded93db63087202db6308a793c27202c2a78fc1a7c17202d806d602b2a5731400d603db63087202d604db6308a7d605b27204731500d606b2a4731600d607db63087206d1edededed93b27203731700b27204731800938cb27203731900018c72050193c27202c2a793c1a7c17202ed938cb27207731a0001731b928cb2db6308b2a5731c00731d0002999a8cb27207731e0002998c720502731f7e9cb1b5a4d901086395e6c672080605eded928cc772080199a37320938cb2db6308720873210001732293e4c672080504e4c6720605047323732405").unwrap();
    let pool_nft_index = 27;
    let oracle_token_id_index = 34;
    let ergo_tree = ErgoTree::sigma_parse_bytes(&ergo_tree_bytes)
        .unwrap()
        .with_constant(
            pool_nft_index,
            token_ids.pool_nft_token_id.token_id().into(),
        )
        .unwrap()
        .with_constant(
            oracle_token_id_index,
            token_ids.oracle_token_id.token_id().into(),
        )
        .unwrap();
    ErgoBox::new(
        b.value,
        ergo_tree,
        b.tokens,
        b.additional_registers,
        b.creation_height,
        b.transaction_id,
        b.index,
    )
    .unwrap()
}

pub(crate) fn find_input_boxes(
    tx: UnsignedTransaction,
    available_boxes: Vec<ErgoBox>,
) -> Vec<ErgoBox> {
    tx.inputs
        .mapped(|i| {
            available_boxes
                .clone()
                .into_iter()
                .find(|b| b.box_id() == i.box_id)
                .unwrap()
        })
        .as_vec()
        .clone()
}

pub fn init_log_tests() {
    // set log level via RUST_LOG=info env var
    env_logger::builder().is_test(true).try_init().unwrap();
}

pub fn generate_token_ids() -> TokenIds {
    TokenIds {
        pool_nft_token_id: PoolTokenId::from_token_id_unchecked(force_any_val::<Digest32>().into()),
        refresh_nft_token_id: RefreshTokenId::from_token_id_unchecked(
            force_any_val::<Digest32>().into(),
        ),
        update_nft_token_id: UpdateTokenId::from_token_id_unchecked(
            force_any_val::<Digest32>().into(),
        ),
        oracle_token_id: OracleTokenId::from_token_id_unchecked(force_any_val::<Digest32>().into()),
        reward_token_id: RewardTokenId::from_token_id_unchecked(force_any_val::<Digest32>().into()),
        ballot_token_id: BallotTokenId::from_token_id_unchecked(force_any_val::<Digest32>().into()),
    }
}

impl TryFrom<(OracleContractParameters, &TokenIds)> for OracleBoxWrapperInputs {
    type Error = OracleContractError;
    fn try_from(
        (contract_parameters, token_ids): (OracleContractParameters, &TokenIds),
    ) -> Result<Self, Self::Error> {
        let contract_inputs = OracleContractInputs::build_with(
            contract_parameters,
            token_ids.pool_nft_token_id.clone(),
        )?;
        Ok(Self {
            contract_inputs,
            oracle_token_id: token_ids.oracle_token_id.clone(),
            reward_token_id: token_ids.reward_token_id.clone(),
        })
    }
}

use serde::{Deserialize, Serialize};

use crate::types::{AreaPosition, UniqueGift};

/// A service message about a transfer with a TON wallet.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TonWalletTransfer {
    /// Unique identifier of the transaction; empty if not sent yet.
    pub transaction_id: String,
    /// Address of the transfer peer in the TON blockchain.
    pub peer_address: String,
    /// Amount as a decimal number in the smallest units of the currency;
    /// negative for outgoing transfers.
    pub amount: String,
    /// Transfer comment, omitted if encrypted.
    pub comment: Option<String>,
}

/// A TON wallet card displayed on a user's profile.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TonWalletCard {
    /// Address of the wallet.
    pub address: String,
    /// Balance as a decimal number in the smallest units of the currency.
    pub amount: String,
    /// Stickers placed on the card.
    pub stickers: Vec<TonWalletCardSticker>,
    /// Address of the NFT whose colors are used for the background, if not
    /// using the default background.
    pub background_nft_address: Option<String>,
}

/// An NFT sticker placed on a TON wallet card.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TonWalletCardSticker {
    /// Position of the sticker on the card.
    pub position: AreaPosition,
    /// NFT shown as the sticker.
    pub nft: TonNft,
}

/// An NFT in the TON blockchain.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TonNft {
    /// Address of the NFT.
    pub address: String,
    /// Collection address, if known.
    pub collection_address: Option<String>,
    /// Index within the collection as a decimal number.
    pub index: String,
    /// Name of the NFT.
    pub name: String,
    /// Description of the NFT.
    pub description: String,
    /// Attributes of the NFT.
    pub attributes: Option<Vec<TonNftAttribute>>,
    /// The corresponding unique gift, if any.
    pub gift: Option<UniqueGift>,
}

/// An attribute of an NFT in the TON blockchain.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TonNftAttribute {
    /// Type of the attribute.
    pub trait_type: String,
    /// Value of the attribute.
    pub value: String,
}

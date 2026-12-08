//! MetaFederation definitions and calculations.

#![allow(clippy::zero_prefixed_literal)] // For dates.

use itertools::Itertools;
use opltypes::*;
use strum::IntoEnumIterator;

use crate::{Entry, Meet};

/// Enum of MetaFederations. These are the entries in the federation selector
/// that don't correspond neatly to just a single federation value.
///
/// Definition of each MetaFederation is in the `contains` function.
///
/// A MetaFederation may override handling of a Federation by sharing its
/// to_string.
#[derive(
    Copy, Clone, Debug, Deserialize, Display, PartialEq, Eq, Serialize, EnumIter, EnumString,
)]
pub enum MetaFederation {
    /// Federations that are exclusively (non-optionally) tested.
    #[strum(to_string = "fully-tested")]
    FullyTested,

    /// All entries that have "Tested = Yes".
    #[strum(to_string = "all-tested")]
    AllTested,

    /// Results for all Belgian IPF Affiliates.
    #[strum(to_string = "all-ipf-belgium")]
    AllIPFBelgium,
    /// Results for the relevant US IPF Affiliate at the time.
    #[strum(to_string = "all-ipf-usa")]
    AllIPFUSA,

    /// Has some strange logic beyond just country inclusion.
    #[strum(to_string = "all-canada")]
    AllCanada,
    #[strum(to_string = "all-uk")]
    AllUK,
    #[strum(to_string = "all-uk-tested")]
    AllUKTested,

    /// WPC, but only Tested entries.
    #[strum(to_string = "awpc")]
    AWPC,

    /// APF, but only Tested entries, and with international results.
    #[strum(to_string = "aapf")]
    AAPF,

    /// BPU, but only tested entries.
    #[strum(to_string = "abpu")]
    ABPU,

    /// AEP, but with international results also.
    #[strum(to_string = "aep")]
    AEP,

    /// IPO, but only tested entries.
    #[strum(to_string = "airishpo")]
    AIrishPO,

    /// AIWBPA, but with international results also.
    #[strum(to_string = "aiwbpa")]
    AIWBPA,

    /// AMP, but with international results also.
    #[strum(to_string = "amp")]
    AMP,

    /// AotearoaPL, but with old IPL-NZ results.
    #[strum(to_string = "aotearoapl")]
    AotearoaPL,

    /// APF, buf with international results.
    #[strum(to_string = "apf")]
    APF,

    /// APLA, but with international results also.
    #[strum(to_string = "apla")]
    APLA,

    /// APParaguay, but with international results also.
    #[strum(to_string = "apparaguay")]
    APParaguay,

    /// APPortugal, but with international results also.
    #[strum(to_string = "apportugal")]
    APPortugal,

    /// APU, but with international results also.
    #[strum(to_string = "apu")]
    APU,
    
    /// AusPL, but with international results also.
    #[strum(to_string = "auspl")]
    AusPL,

    /// AusPL Tested, but with international results also.
    #[strum(to_string = "auspl-tested")]
    AusPLTested,

    /// BDFPA, but with international results also.
    #[strum(to_string = "bdfpa")]
    BDFPA,

    /// BelPF, but with international results also.
    #[strum(to_string = "belpf")]
    BelPF,

    /// The BP federation is made up of smaller divisional federations,
    /// but people expect to see them all lumped together.
    #[strum(to_string = "bp")]
    BP,

    /// BPA, but with international results also.
    #[strum(to_string = "bpa")]
    BPA,

    /// BPC, but with international results also.
    #[strum(to_string = "bpc")]
    BPC,

    /// BPU, but with international results also.
    #[strum(to_string = "bpu")]
    BPU,

    /// BulgarianPF, but with international results also.
    #[strum(to_string = "bulgarianpf")]
    BulgarianPF,

    /// BVDK, but with international results also.
    #[strum(to_string = "bvdk")]
    BVDK,

    /// CANPL, including CPU results prior to the rename.
    #[strum(to_string = "canpl")]
    CANPL,

    /// CBLB, but with international results also.
    #[strum(to_string = "cblb")]
    CBLB,

    /// CPU, but with international results also.
    #[strum(to_string = "cpu")]
    CPU,

    /// CSST, but with international results also.
    #[strum(to_string = "csst")]
    CSST,

    /// CTPA, but with international results also.
    #[strum(to_string = "ctpa")]
    CTPA,

    /// CyprusPF, but with international results also.
    #[strum(to_string = "cypruspf")]
    CyprusPF,

    /// DPL, but with international results also.
    #[strum(to_string = "dpl")]
    DPL,

    /// DSF, but with international results also.
    #[strum(to_string = "dsf")]
    DSF,

    /// EgyptPF, but with international results also.
    #[strum(to_string = "egyptpf")]
    EgyptPF,

    /// EJTL, but with international results also.
    #[strum(to_string = "ejtl")]
    EJTL,

    /// EPA, but with BP and international results also.
    #[strum(to_string = "epa")]
    EPA,

    /// FALPO, but with international results also.
    #[strum(to_string = "falpo")]
    FALPO,

    /// FAPL, but with international results also.
    #[strum(to_string = "fapl")]
    FAPL,

    /// FCLP, but with international results also
    #[strum(to_string = "fclp")]
    FCLP,

    /// FCP, but with international results also
    #[strum(to_string = "fcp")]
    FCP,

    /// FDNLP, but with international results also
    #[strum(to_string = "fdnlp")]
    FDNLP,

    /// FECAPOLIF, but with international results also.
    #[strum(to_string = "fecapolif")]
    FECAPOLIF,

    /// FECHIPO, but with international results also.
    #[strum(to_string = "fechipo")]
    FECHIPO,

    /// FEDELEPO, but with international results also.
    #[strum(to_string = "fedelepo")]
    FEDELEPO,

    /// Fedepotencia, but with international results also.
    #[strum(to_string = "fedepotencia")]
    Fedepotencia,

    /// FEFICULP, but with international results also.
    #[strum(to_string = "feficulp")]
    FEFICULP,

    /// FEMEPO, but with international results also.
    #[strum(to_string = "femepo")]
    FEMEPO,

    /// FEVEPO, but with international results also.
    #[strum(to_string = "fevepo")]
    FEVEPO,

    /// FFForce, but with international results also.
    #[strum(to_string = "ffforce")]
    FFForce,

    /// FijiPF, but with international results also.
    #[strum(to_string = "fijipf")]
    FijiPF,

    /// FIPL, but with international results also.
    #[strum(to_string = "fipl")]
    FIPL,

    /// FMPB, but with international results also.
    #[strum(to_string = "fmpb")]
    FMPB,

    /// FPP, but with international results also.
    #[strum(to_string = "fpp")]
    FPP,

    /// FPPR, but with international results also.
    #[strum(to_string = "fppr")]
    FPPR,

    /// FPR, but with international results also.
    #[strum(to_string = "fpr")]
    FPR,

    /// FRPL, but with international results also.
    #[strum(to_string = "frpl")]
    FRPL,

    /// FTFCP, but with international results also.
    #[strum(to_string = "ftfcp")]
    FTFCP,

    /// FULP, but with international results also.
    #[strum(to_string = "fulp")]
    FULP,

    /// GAPLF, but with international results also.
    #[strum(to_string = "gaplf")]
    GAPLF,

    /// GPC, but with affiliate results also.
    #[strum(to_string = "gpcaff")]
    GPCAff,

    /// GPC-AUS, but excluding non-Australian lifters.
    #[strum(to_string = "gpc-aus")]
    #[serde(rename = "GPC-AUS")]
    GPCAUS,

    /// GPC-GB, but with international results also.
    #[strum(to_string = "gpc-gb")]
    #[serde(rename = "GPC-GB")]
    GPCGB,

    /// GPC-CRO, but including HPO results and excluding non-Croatians.
    #[strum(to_string = "gpc-cro")]
    #[serde(rename = "GPC-CRO")]
    GPCCRO,

    /// HKWPA, but with international results also.
    #[strum(to_string = "hkwpa")]
    HKWPA,

    /// HPF, but with international results also.
    #[strum(to_string = "hpf")]
    HPF,

    /// HPLS, but excluding non-Croatian lifters.
    #[strum(to_string = "hpls")]
    HPLS,

    /// Hunpower, but with international results also.
    #[strum(to_string = "hunpower")]
    Hunpower,

    /// ILPF, but with international results also.
    #[strum(to_string = "ilpf")]
    ILPF,

    /// IPA, but only counting meets held in Canada.
    #[strum(to_string = "ipa-can")]
    IPACAN,

    /// IPC, but seeded from USPA nationals.
    #[strum(to_string = "ipc")]
    IPC,

    /// IPF including all affiliates, local and regional.
    #[strum(to_string = "ipf-and-affiliates")]
    IPFAndAffiliates,

    /// IPF including select international sub-affiliates.
    #[strum(to_string = "ipf-internationals")]
    IPFInternationals,

    /// IPF-China, but with international results also.
    #[strum(to_string = "ipf-china")]
    IPFChina,

    /// IPL-Chile
    #[strum(to_string = "iplchile")]
    IPLChile,

    /// IPL-Chile Tested
    #[strum(to_string = "iplchile-tested")]
    IPLChileTested,

    /// IPL-China, plus IPL results for Chinese lifters.
    #[strum(to_string = "ipl-china")]
    IPLChina,

    /// IPL-China MetaFederation, but only for Tested entries.
    #[strum(to_string = "iplchina-tested")]
    IPLChinaTested,

    /// IPL-Russia, plus IPL results for Russian lifters.
    #[strum(to_string = "ipl-russia")]
    IPLRussia,

    /// IPL-Russia MetaFederation, but only for Tested entries.
    #[strum(to_string = "iplrussia-tested")]
    IPLRussiaTested,

    /// IranBBF, but with international results also.
    #[strum(to_string = "iranbbf")]
    IranBBF,

    /// IraqPF, but with international results also.
    #[strum(to_string = "iraqpf")]
    IraqPF,

    /// IrishPF, but with international results also.
    #[strum(to_string = "irishpf")]
    IrishPF,

    /// IrishPO, excluding non-Irish lifters and including WPC results.
    #[strum(to_string = "irishpo")]
    IrishPO,

    /// JPA, but with international results also.
    #[strum(to_string = "jpa")]
    JPA,

    /// KBGV, but with international results also.
    #[strum(to_string = "kbgv")]
    KBGV,

    /// KDKS, but with international results also.
    #[strum(to_string = "kdks")]
    KDKS,

    /// KNKFSP, but with international results also.
    #[strum(to_string = "knkf-sp")]
    #[serde(rename = "KNKF-SP")]
    KNKFSP,

    /// KPC, but with international results also.
    #[strum(to_string = "kpc")]
    KPC,

    /// KPF, but with international results also.
    #[strum(to_string = "kpf")]
    KPF,

    /// KRAFT, but with international results also.
    #[strum(to_string = "kraft")]
    KRAFT,

    /// lebanonpf, but with international results also.
    #[strum(to_string = "lebanonpf")]
    LebanonPF,

    /// LFPH, but with international results also.
    #[strum(to_string = "lfph")]
    LFPH,

    /// libyapf, but with international results also.
    #[strum(to_string = "libyapf")]
    LibyaPF,

    /// LJTF, but with international results also.
    #[strum(to_string = "ljtf")]
    LJTF,

    /// LPF, but with international results also.
    #[strum(to_string = "lpf")]
    LPF,

    /// MaltaPA, but with international results also.
    #[strum(to_string = "maltapa")]
    MaltaPA,

    /// ManxPL, but with BP and international results also.
    #[strum(to_string = "manxpl")]
    ManxPL,

    /// MAP, but with international results also.
    #[strum(to_string = "map")]
    MAP,

    /// MUPF, but with international results also.
    #[strum(to_string = "mupf")]
    MUPF,

    /// NauruPF, but with international results also.
    #[strum(to_string = "naurupf")]
    NauruPF,

    /// NIPF, but with BP and international results also.
    #[strum(to_string = "nipf")]
    NIPF,

    /// NPAJ, but with international results also.
    #[strum(to_string = "npaj")]
    NPAJ,

    /// NSF, but with international results also.
    #[strum(to_string = "nsf")]
    NSF,

    /// NZPF, but with international results also.
    #[strum(to_string = "nzpf")]
    NZPF,

    /// NZPU tested
    #[strum(to_string = "nzpu-tested")]
    NZPUTested,

    /// OCWP, but with international results also.
    #[strum(to_string = "ocwp")]
    OCWP,

    /// OEVK, but with international results also.
    #[strum(to_string = "oevk")]
    OEVK,

    /// PA, but excluding non-Australian lifters.
    #[strum(to_string = "pa")]
    PA,

    /// PAP, but with international results also.
    #[strum(to_string = "pap")]
    PAP,

    /// PFBD, but with international results also
    #[strum(to_string = "pfbd")]
    PFBD,

    /// PI, but with international results also.
    #[strum(to_string = "pi")]
    PI,

    /// PLRD, but with international results also.
    #[strum(to_string = "plrd")]
    PLRD,

    /// PLSS, but with international results also.
    #[strum(to_string = "plss")]
    PLSS,

    /// PLZS, but with international results also.
    #[strum(to_string = "plzs")]
    PLZS,

    /// PNGPF, but with international results also.
    #[strum(to_string = "pngpf")]
    PNGPF,

    /// POSK, but with international results also.
    #[strum(to_string = "posk")]
    POSK,

    /// PS, but with international results also.
    #[strum(to_string = "ps")]
    PS,

    /// PWFL, but with international results also.
    #[strum(to_string = "pwfl")]
    PWFL,

    /// PZKFiTS, but with international results also.
    #[strum(to_string = "pzkfits")]
    PZKFiTS,

    /// QatarPL, but with international results also.
    #[strum(to_string = "qatarpl")]
    QatarPL,

    /// RBPF, but with international results also.
    #[strum(to_string = "rbpf")]
    RBPF,

    /// SAFKST, but with international results also.
    #[strum(to_string = "safkst")]
    SAFKST,

    /// SAFP, but with international results also.
    #[strum(to_string = "safp")]
    SAFP,

    /// SAPF, but with international results also.
    #[strum(to_string = "sapf")]
    SAPF,

    /// ScottishPL, but with BP and international results also.
    #[strum(to_string = "scottishpl")]
    ScottishPL,

    /// SLPF, but with international results also.
    #[strum(to_string = "slpf")]
    SLPF,

    /// SSAU, but with international results also.
    #[strum(to_string = "ssau")]
    SSAU,

    /// SSF, but with international results also.
    #[strum(to_string = "ssf")]
    SSF,

    /// SSSC, but with international results also.
    #[strum(to_string = "sssc")]
    SSSC,

    /// SVNL, but with international results also.
    #[strum(to_string = "svnl")]
    SVNL,

    /// SwissPL, but with international results also.
    #[strum(to_string = "swisspl")]
    SwissPL,

    /// TAAP, but with international results also.
    #[strum(to_string = "taap")]
    TAAP,

    /// ThaiPF, excluding non-Thai lifters and including IPF results.
    #[strum(to_string = "thaipf")]
    ThaiPF,

    /// TPSSF, but with international results also.
    #[strum(to_string = "tpssf")]
    TPSSF,

    /// TTPF, but with international results also.
    #[strum(to_string = "ttpf")]
    TTPF,

    /// UAEPL, but with international results also.
    #[strum(to_string = "uaepl")]
    UAEPL,

    /// UgandaPF, but with international results also.
    #[strum(to_string = "ugandapf")]
    UgandaPF,

    /// UKIPL
    #[strum(to_string = "ukipl")]
    UKIPL,

    /// UKIPL Tested
    #[strum(to_string = "ukipl-tested")]
    UKIPLTested,

    /// UKPU Tested
    #[strum(to_string = "ukpu-tested")]
    UKPUTested,

    /// UkrainePF, but with international results also.
    #[strum(to_string = "ukrainepf")]
    UkrainePF,

    /// USVIPF, but with international results also.
    #[strum(to_string = "usvipf")]
    USVIPF,

    /// USAPL, but with international results also.
    #[strum(to_string = "usapl")]
    USAPL,

    /// USAPL, which apparently has an Australian affiliate now.
    #[strum(to_string = "usapl-australia")]
    #[serde(rename = "USAPL-Australia")]
    USAPLAustralia,

    /// USPA, plus IPL results for American lifters.
    #[strum(to_string = "uspa")]
    USPA,

    /// USPA MetaFederation, but only for Tested entries.
    #[strum(to_string = "uspa-tested")]
    USPATested,

    /// USPC, plus IPC results for American lifters.
    #[strum(to_string = "uspc")]
    USPC,

    /// USPC MetaFederation, but only for Tested entries.
    #[strum(to_string = "uspc-tested")]
    USPCTested,

    /// VGPF, but with international results also.
    #[strum(to_string = "vgpf")]
    VGPF,

    /// VPF, but with international results also.
    #[strum(to_string = "vpf")]
    VPF,

    /// WelshPA, but with BP and international results also.
    #[strum(to_string = "welshpa")]
    WelshPA,

    /// WP-Nauru, but with international results also.
    #[strum(to_string = "wp-nauru")]
    WPNauru,

    /// WP-USA, but with international results also.
    #[strum(to_string = "wp-usa")]
    WPUSA,

    /// WRPF including all affiliates, local and regional.
    #[strum(to_string = "wrpf-and-affiliates")]
    WRPFAndAffiliates,

    /// WRPF-Europe including European countries.
    #[strum(to_string = "wrpf-europe")]
    #[serde(rename = "WRPF-EUROPE")]
    WRPFEurope,

    /// WRPF-Latam including South American countries.
    #[strum(to_string = "wrpf-latam")]
    #[serde(rename = "WRPF-LATAM")]
    WRPFLatam,

    /// WRPF-CAN, but only for Tested entries.
    #[strum(to_string = "wrpf-can-tested")]
    #[serde(rename = "WRPF-CAN-Tested")]
    WRPFCANTested,

    /// WRPF-UK, but only for Tested entries.
    #[strum(to_string = "wrpf-uk-tested")]
    #[serde(rename = "WRPF-UK-Tested")]
    WRPFUKTested,

    /// WRPF-USA.
    #[strum(to_string = "wrpf-usa")]
    #[serde(rename = "WRPF-USA")]
    WRPFUSA,

    /// WRPF-USA, but only for Tested entries.
    #[strum(to_string = "wrpf-usa-tested")]
    #[serde(rename = "WRPF-USA-Tested")]
    WRPFUSATested,

    /// WUAP-CRO, but including HPO results and excluding non-Croatians.
    #[strum(to_string = "wuap-cro")]
    #[serde(rename = "WUAP-CRO")]
    WUAPCRO,
}

/// Helper function for MetaFederation::contains() for AllCountry meta-feds.
#[inline]
fn is_from(country: Country, entry: &Entry, meet: &Meet) -> bool {
    entry.lifter_country == Some(country)
        || (entry.lifter_country.is_none() && meet.federation.home_country() == Some(country))
}

/// Helper macro for specifying a country-based federation that allows lifters
/// to also compete in international affiliates.
macro_rules! affiliation {
    ($meet:ident, $entry:ident, $fed:path, $($affiliates:path),+) => {
        {
            let country: Option<Country> = $fed.home_country();
            match $meet.federation {
                $fed => {
                    $entry.lifter_country.is_none()
                        || $entry.lifter_country == country
                }
                $($affiliates)|+ => {
                    $entry.lifter_country == country
                }
                _ => false,
            }
        }
    };
}

#[rustfmt::skip::macros(date)]
impl MetaFederation {
    /// Defines whether a given `Entry` is part of the MetaFederation.
    ///
    /// Matching is done on Entries instead of on Meets since a MetaFederation
    /// can include Entry-specific information such as Tested status.
    pub fn contains(self, entry: &Entry, meets: &[Meet]) -> bool {
        use Federation::*;
        let meet: &Meet = &meets[entry.meet_id as usize];

        match self {
            MetaFederation::FullyTested => {
                // Still check entry.tested: some fully-tested federations
                // existed before drug-testing was available.
                entry.tested && meet.federation.is_fully_tested(meet.date)
            }
            MetaFederation::AllTested => entry.tested,

            MetaFederation::AllIPFBelgium => {
                is_from(Country::Belgium, entry, meet)
                    && (meet.federation == Federation::KBGV
                        || meet.federation == Federation::RBPF
                        || meet.federation == Federation::LFPH
                        || meet.federation == Federation::VGPF
                        || meet.federation == Federation::IPF
                        || meet.federation == Federation::EPF)
            }
            MetaFederation::AllCanada => {
                entry.lifter_country == Some(Country::Canada)
                    || (entry.lifter_country.is_none()
                        && (meet.federation.home_country() == Some(Country::Canada)
                            || MetaFederation::IPACAN.contains(entry, meets)))
            }
            // Results for USA lifters in the IPF affiliate at the given time.
            MetaFederation::AllIPFUSA => {
                is_from(Country::USA, entry, meet)
                    && (((meet.federation == Federation::USAPL && meet.date <= date!(2021-11-07))
                        || meet.federation == AMP
                        || meet.federation == NAPF
                        || meet.federation == IPF)
                        || (meet.federation == USPF && meet.date < date!(1997-12-05)))
            }
            MetaFederation::AllUK => {
                // UK lifters sometimes switch country affiliation from UK to Ireland
                // when they compete IrishPF.
                //
                // Assume that all IrishPF lifting is done for Ireland,
                // even if the lifter is marked as UK.
                if meet.federation == Federation::IrishPF {
                    false
                } else {
                    entry.lifter_country.is_some_and(|c| c.is_in_uk())
                        || (entry.lifter_country.is_none()
                            && meet.federation.home_country().is_some_and(|c| c.is_in_uk()))
                }
            }
            MetaFederation::AllUKTested => {
                entry.tested && MetaFederation::AllUK.contains(entry, meets)
            }

            MetaFederation::AAPF => entry.tested && affiliation!(meet, entry, APF, WPC),
            MetaFederation::ABPU => {
                entry.tested
                    && (meet.federation == Federation::BPU
                        || (meet.federation == Federation::WPC
                            && entry.lifter_country.is_some_and(|c| c.is_in_uk())
                            && meet.date.year() >= 2013))
            }
            MetaFederation::AEP => affiliation!(meet, entry, AEP, IPF, EPF),
            MetaFederation::AIrishPO => {
                entry.tested
                    && (meet.federation == Federation::IrishPO
                        || (meet.federation == Federation::WPC
                            && entry.lifter_country == Some(Country::Ireland)))
            }
            MetaFederation::AIWBPA => affiliation!(meet, entry, AIWBPA, IPF, AsianPF),
            MetaFederation::AMP => {
                affiliation!(meet, entry, AMP, IPF, NAPF) && meet.date.year() >= 2022
            }
            MetaFederation::AotearoaPL => {
                // AotearoaPL is IPLNZ after dropping affiliation with the IPL.
                meet.federation == Federation::AotearoaPL
                    || (meet.federation == IPLNZ && meet.date <= date!(2026-03-01))
            }
            MetaFederation::APF => affiliation!(meet, entry, APF, WPC),

            // APLA formed in 2024 and became IPF and ORPF/CommonwealthPF affiliate at this time, replacing APU.
            MetaFederation::APLA => {
                affiliation!(meet, entry, APLA, IPF, ORPF, CommonwealthPF)
                    && meet.date.year() >= 2024
            }
            MetaFederation::APParaguay => affiliation!(meet, entry, APParaguay, GPA),
            MetaFederation::APPortugal => affiliation!(meet, entry, APPortugal, IPF, EPF),

            // APU formed in 2018 and was IPF affiliate until early 2024.
            // APU was originally affiliated to ORPF but changed to AsianPF from 2021.
            MetaFederation::APU => {
                ((2018..2021).contains(&meet.date.year())
                    && affiliation!(meet, entry, APU, IPF, CommonwealthPF, ORPF))
                    || ((2021..2024).contains(&meet.date.year())
                        && affiliation!(meet, entry, APU, IPF, CommonwealthPF, AsianPF))
            }
            MetaFederation::AusPL => {
                meet.federation == Federation::AusPL
                    || (
                        meet.federation.sanctioning_body(meet.date).is_some_and(|b| b == Federation::IPL)
                            && entry.lifter_country.is_some_and(|c| c == Country::Australia)
                    )
            }
            MetaFederation::AusPLTested => {
                (
                    meet.federation == Federation::AusPL
                        || (
                            meet.federation.sanctioning_body(meet.date).is_some_and(|b| b == Federation::IPL)
                                && entry.lifter_country.is_some_and(|c| c == Country::Australia)
                        )
                ) && entry.tested
            }
            MetaFederation::UKPUTested => meet.federation == Federation::UKPU && entry.tested,
            MetaFederation::NZPUTested => meet.federation == Federation::NZPU && entry.tested,
            MetaFederation::AWPC => meet.federation == Federation::WPC && entry.tested,
            MetaFederation::BelPF => affiliation!(meet, entry, BelPF, IPF, EPF),
            MetaFederation::BP => {
                meet.federation == Federation::BAWLA
                    || meet.federation == Federation::BP
                    || meet.federation == Federation::EPA
                    || meet.federation == Federation::NIPF
                    || meet.federation == Federation::ScottishPL
                    || meet.federation == Federation::WelshPA
                    || meet.federation == Federation::ManxPL

                    // British lifters expect their international results included.
                    || (entry.lifter_country.is_some_and(|c| c.is_in_uk()) &&
                        (meet.federation == Federation::IPF
                         || meet.federation == Federation::EPF
                         || meet.federation == Federation::CommonwealthPF))
            }
            MetaFederation::BDFPA => {
                meet.federation == Federation::BDFPA
                    || (meet.federation == Federation::WDFPF
                        && entry.lifter_country.is_some_and(|c| c.is_in_uk()))
            }
            MetaFederation::BPC => {
                meet.federation == Federation::BPC
                    || (meet.federation == Federation::WPC
                        && entry.lifter_country.is_some_and(|c| c.is_in_uk())
                        && meet.date.year() <= 2012)
            }
            MetaFederation::BPU => {
                meet.federation == Federation::BPU
                    || (meet.federation == Federation::WPC
                        && entry.lifter_country.is_some_and(|c| c.is_in_uk())
                        && meet.date.year() >= 2013)
            }
            MetaFederation::BPA => affiliation!(meet, entry, BPA, IPF, NAPF),
            MetaFederation::BulgarianPF => affiliation!(meet, entry, BulgarianPF, IPF, EPF),
            MetaFederation::BVDK => match meet.federation {
                // BVDG is the precursor to the BVDK.
                Federation::BVDG | Federation::BVDK => {
                    entry.lifter_country.is_none() || entry.lifter_country == Some(Country::Germany)
                }
                Federation::IPF | Federation::EPF => entry.lifter_country == Some(Country::Germany),
                _ => false,
            },
            MetaFederation::CANPL => match meet.federation {
                Federation::CANPL | Federation::CPU => {
                    entry.lifter_country.is_none() || entry.lifter_country == Some(Country::Canada)
                }
                NAPF | CommonwealthPF | IPF => entry.lifter_country == Some(Country::Canada),
                _ => false,
            },
            MetaFederation::CBLB => affiliation!(meet, entry, CBLB, IPF, FESUPO, NAPF),
            MetaFederation::CPU => affiliation!(meet, entry, CPU, IPF, NAPF, CommonwealthPF),
            MetaFederation::CSST => affiliation!(meet, entry, CSST, IPF, EPF),
            MetaFederation::CTPA => affiliation!(meet, entry, CTPA, IPF, AsianPF),
            MetaFederation::CyprusPF => affiliation!(meet, entry, CyprusPF, IPF, EPF),
            MetaFederation::DPL => affiliation!(meet, entry, DPL, IPL),
            MetaFederation::DSF => affiliation!(meet, entry, DSF, IPF, EPF, NordicPF),
            MetaFederation::EgyptPF => {
                affiliation!(
                    meet, entry, EgyptPF, IPF, AfricanPF, UAEPL, SSSC, KPC, QatarPL
                )
            } //Egypt use gulf meets for Team and Records
            MetaFederation::EJTL => affiliation!(meet, entry, EJTL, IPF, EPF, NordicPF),
            MetaFederation::EPA => affiliation!(meet, entry, EPA, IPF, EPF, BP, CommonwealthPF),
            MetaFederation::FALPO => affiliation!(meet, entry, FALPO, IPF, FESUPO, NAPF),
            MetaFederation::FAPL => affiliation!(meet, entry, FAPL, IPF, AfricanPF),
            MetaFederation::FCLP => affiliation!(meet, entry, FCLP, IPF, FESUPO, NAPF),
            MetaFederation::FCP => affiliation!(meet, entry, FCP, IPF, EPF),
            MetaFederation::FDNLP => affiliation!(meet, entry, FDNLP, IPF, FESUPO, NAPF),
            MetaFederation::FECAPOLIF => affiliation!(meet, entry, FECAPOLIF, IPF, AfricanPF),
            MetaFederation::FECHIPO => affiliation!(meet, entry, FECHIPO, IPF, FESUPO, NAPF),
            MetaFederation::FEDELEPO => affiliation!(meet, entry, FEDELEPO, IPF, FESUPO, NAPF),
            MetaFederation::Fedepotencia => {
                affiliation!(meet, entry, Fedepotencia, IPF, FESUPO, NAPF)
            }
            MetaFederation::FEFICULP => affiliation!(meet, entry, FEFICULP, IPF, FESUPO, NAPF),
            MetaFederation::FEMEPO => affiliation!(meet, entry, FEMEPO, IPF, NAPF),
            MetaFederation::FEVEPO => affiliation!(meet, entry, FEVEPO, IPF, FESUPO, NAPF),
            MetaFederation::FFForce => {
                (
                    meet.federation == Federation::FFForce
                    && (entry.lifter_country.is_none() || entry.lifter_country == Some(Country::France))
                )
                // The FFHMFAC is the precursor to the FFForce.
                || (
                        meet.federation == Federation::FFHMFAC
                        && (entry.lifter_country.is_none() || entry.lifter_country == Some(Country::France))
                    )
                // French lifters expect their international results included.
                || (
                        is_from(Country::France, entry, meet)
                        && (meet.federation == Federation::IPF || meet.federation == Federation::EPF)
                    )
            }
            MetaFederation::FijiPF => affiliation!(meet, entry, FijiPF, IPF, ORPF, CommonwealthPF),
            MetaFederation::FIPL => affiliation!(meet, entry, FIPL, IPF, EPF),
            MetaFederation::FPP => affiliation!(meet, entry, FPP, IPF, NAPF),
            MetaFederation::FMPB => affiliation!(meet, entry, FMPB, AfricanPF, IPF),
            MetaFederation::FPPR => affiliation!(meet, entry, FPPR, IPF, NAPF),
            MetaFederation::FPR => affiliation!(meet, entry, FPR, IPF, EPF, AsianPF),
            MetaFederation::FRPL => affiliation!(meet, entry, FRPL, IPF, EPF),
            MetaFederation::FTFCP => affiliation!(meet, entry, FTFCP, IPF, AfricanPF),
            MetaFederation::FULP => affiliation!(meet, entry, FULP, IPF, FESUPO, NAPF),
            MetaFederation::GAPLF => {
                affiliation!(meet, entry, GAPLF, IPF, FESUPO, NAPF, CommonwealthPF)
            }
            MetaFederation::GPCAff => {
                meet.federation.sanctioning_body(meet.date) == Some(Federation::GPC)
            }
            MetaFederation::GPCAUS => affiliation!(meet, entry, GPCAUS, GPC),
            MetaFederation::GPCGB => match meet.federation {
                Federation::GPCGB => true,
                fed => {
                    if let Some(country) = entry.lifter_country {
                        country.is_in_uk()
                            && country != Country::NorthernIreland
                            && fed.sanctioning_body(meet.date) == Some(Federation::GPC)
                    } else {
                        false
                    }
                }
            },
            MetaFederation::GPCCRO => {
                (meet.federation == Federation::GPCCRO || meet.federation == Federation::HPO)
                    && (entry.lifter_country.is_none()
                        || entry.lifter_country == Some(Country::Croatia))
            }
            MetaFederation::HKWPA => affiliation!(meet, entry, HKWPA, IPF, AsianPF),
            MetaFederation::HPF => affiliation!(meet, entry, HPF, IPF, EPF),
            MetaFederation::HPLS => affiliation!(meet, entry, HPLS, IPF, EPF),
            MetaFederation::Hunpower => affiliation!(meet, entry, Hunpower, IPF, EPF),
            MetaFederation::ILPF => affiliation!(meet, entry, ILPF, IPF, EPF),
            MetaFederation::IPACAN => {
                meet.federation == Federation::IPA && meet.country == Country::Canada
            }
            MetaFederation::IPC => {
                meet.federation == Federation::IPC
                    || (meet.federation == USPC && meet.name.starts_with("Americas"))
            }
            MetaFederation::IPFAndAffiliates => {
                meet.federation.sanctioning_body(meet.date) == Some(Federation::IPF)
            }
            MetaFederation::IPFInternationals => matches!(
                meet.federation,
                Federation::IPF
                    | Federation::AfricanPF
                    | Federation::AsianPF
                    | Federation::EPF
                    | Federation::FESUPO
                    | Federation::NAPF
                    | Federation::ORPF
                    | Federation::CommonwealthPF
            ),
            MetaFederation::IPFChina => affiliation!(meet, entry, IPFChina, IPF, AsianPF),
            MetaFederation::IPLChile => affiliation!(meet, entry, IPLChile, IPL),
            MetaFederation::IPLChileTested => {
                entry.tested && MetaFederation::IPLChile.contains(entry, meets)
            }
            MetaFederation::IPLChina => affiliation!(meet, entry, IPLChina, IPL),
            MetaFederation::IPLChinaTested => {
                entry.tested && MetaFederation::IPLChina.contains(entry, meets)
            }
            MetaFederation::IPLRussia => affiliation!(meet, entry, IPLRussia, IPL),
            MetaFederation::IPLRussiaTested => {
                entry.tested && MetaFederation::IPLRussia.contains(entry, meets)
            }
            MetaFederation::IranBBF => affiliation!(meet, entry, IranBBF, IPF, AsianPF),
            MetaFederation::IraqPF => affiliation!(meet, entry, IraqPF, IPF, AsianPF),
            MetaFederation::IrishPF => affiliation!(meet, entry, IrishPF, IPF, EPF),
            MetaFederation::IrishPO => affiliation!(meet, entry, IrishPO, WPC),
            MetaFederation::JPA => affiliation!(meet, entry, JPA, IPF, AsianPF),
            MetaFederation::KBGV => affiliation!(meet, entry, KBGV, IPF, EPF, RBPF, LFPH, VGPF), // include flemish + walloon + belgian national + international results
            MetaFederation::KNKFSP => affiliation!(meet, entry, KNKFSP, NPB, IPF, EPF),
            MetaFederation::LebanonPF => affiliation!(meet, entry, LebanonPF, IPF, AsianPF),
            MetaFederation::LFPH => affiliation!(meet, entry, LFPH, IPF, EPF, KBGV, RBPF), // include walloon + belgian national + international results
            MetaFederation::LibyaPF => affiliation!(meet, entry, LibyaPF, IPF, AfricanPF),
            MetaFederation::LJTF => affiliation!(meet, entry, LJTF, IPF, EPF),
            MetaFederation::LPF => affiliation!(meet, entry, LPF, IPF, EPF),
            MetaFederation::KDKS => {
                affiliation!(meet, entry, KDKS, IPF, EPF) && meet.date.year() >= 2020
            }
            MetaFederation::KPC => affiliation!(meet, entry, KPC, IPF, AsianPF, UAEPL), // Kuwait often use UAE meets for team selection
            MetaFederation::KPF => affiliation!(meet, entry, KPF, IPF, AsianPF),
            MetaFederation::KRAFT => affiliation!(meet, entry, KRAFT, IPF, EPF, NordicPF),
            MetaFederation::MaltaPA => affiliation!(meet, entry, MaltaPA, IPF, EPF),
            MetaFederation::ManxPL => {
                affiliation!(meet, entry, ManxPL, IPF, EPF, BP, EPA, CommonwealthPF)
            }
            MetaFederation::MAP => affiliation!(meet, entry, MAP, IPF, AsianPF),
            MetaFederation::MUPF => affiliation!(meet, entry, MUPF, IPF, AsianPF),
            MetaFederation::NauruPF => affiliation!(meet, entry, NauruPF, IPF, ORPF),
            MetaFederation::NIPF => affiliation!(meet, entry, NIPF, IPF, EPF, BP, CommonwealthPF),
            MetaFederation::NPAJ => affiliation!(meet, entry, NPAJ, IPF, NAPF),
            MetaFederation::NSF => affiliation!(meet, entry, NSF, IPF, EPF, NordicPF),
            MetaFederation::NZPF => {
                meet.federation == Federation::NZPF
                    || meet.federation == Federation::NZAWLA
                    // New Zealand lifters expect their international results included.
                    || is_from(Country::NewZealand, entry, meet) &&
                        (meet.federation == Federation::IPF
                         || meet.federation == Federation::CommonwealthPF
                         || meet.federation == Federation::ORPF
                         || (meet.federation == Federation::OceaniaPF && meet.date.year() <= 2017))
            }
            MetaFederation::OCWP => affiliation!(meet, entry, OCWP, IPF, AsianPF),
            MetaFederation::OEVK => affiliation!(meet, entry, OEVK, IPF, EPF),
            MetaFederation::PA => affiliation!(meet, entry, PA, WP),
            MetaFederation::PAP => affiliation!(meet, entry, PAP, IPF, AsianPF),
            MetaFederation::PFBD => affiliation!(meet, entry, PFBD, IPF, AsianPF, CommonwealthPF),
            MetaFederation::PI => affiliation!(meet, entry, PI, IPF, AsianPF, CommonwealthPF),
            MetaFederation::PLRD => affiliation!(meet, entry, PLRD, IPF, NAPF),
            MetaFederation::PLSS => affiliation!(meet, entry, PLSS, IPF, EPF),
            MetaFederation::PLZS => affiliation!(meet, entry, PLZS, IPF, EPF),
            MetaFederation::PNGPF => affiliation!(meet, entry, PNGPF, IPF, ORPF),
            MetaFederation::POSK => affiliation!(meet, entry, POSK, IPF, AsianPF),
            MetaFederation::PS => affiliation!(meet, entry, PS, IPF, AsianPF, CommonwealthPF),
            MetaFederation::PWFL => affiliation!(meet, entry, PWFL, IPF, EPF),
            MetaFederation::PZKFiTS => affiliation!(meet, entry, PZKFiTS, IPF, EPF),
            MetaFederation::QatarPL => affiliation!(meet, entry, QatarPL, IPF, AsianPF),
            MetaFederation::RBPF => affiliation!(meet, entry, KBGV, IPF, EPF, RBPF, LFPH, VGPF), // include flemish + walloon + belgian national + international results
            MetaFederation::SAFKST => affiliation!(meet, entry, SAFKST, IPF, EPF),
            MetaFederation::SAFP => affiliation!(meet, entry, SAFP, IPF, AsianPF),
            MetaFederation::SAPF => affiliation!(meet, entry, SAPF, IPF, AfricanPF, CommonwealthPF),
            MetaFederation::ScottishPL => {
                affiliation!(meet, entry, ScottishPL, IPF, EPF, BP, CommonwealthPF)
            }
            MetaFederation::SLPF => affiliation!(meet, entry, SLPF, IPF, AsianPF, CommonwealthPF),
            MetaFederation::SSAU => {
                affiliation!(meet, entry, SSAU, WDFPF) && meet.date.year() >= 2024
            }
            MetaFederation::SSF => affiliation!(meet, entry, SSF, IPF, EPF, NordicPF),
            MetaFederation::SSSC => affiliation!(meet, entry, SSSC, IPF, AsianPF),
            MetaFederation::SVNL => affiliation!(meet, entry, SVNL, IPF, EPF, NordicPF),
            MetaFederation::SwissPL => {
                let country: Option<Country> = SwissPL.home_country();
                match meet.federation {
                    SwissPL => entry.lifter_country.is_none() || entry.lifter_country == country,
                    IPF | EPF => {
                        entry.lifter_country == country
                            && SwissPL.sanctioning_body(meet.date) == Some(IPF)
                    }
                    _ => false,
                }
            }
            MetaFederation::TAAP => affiliation!(meet, entry, TAAP, IPF, AsianPF),
            MetaFederation::ThaiPF => affiliation!(meet, entry, ThaiPF, IPF, AsianPF),
            MetaFederation::TPSSF => affiliation!(meet, entry, TPSSF, IPF, EPF),
            MetaFederation::TTPF => {
                affiliation!(meet, entry, TTPF, IPF, NAPF, FESUPO, CommonwealthPF)
            }
            MetaFederation::UAEPL => affiliation!(meet, entry, UAEPL, IPF, AsianPF, OceaniaPF),
            MetaFederation::UgandaPF => affiliation!(meet, entry, UgandaPF, WP),
            MetaFederation::UkrainePF => affiliation!(meet, entry, UkrainePF, IPF, EPF),
            MetaFederation::USVIPF => affiliation!(meet, entry, USVIPF, IPF, NAPF),
            MetaFederation::UKIPL => affiliation!(meet, entry, UKIPL, IPL),
            MetaFederation::UKIPLTested => {
                entry.tested && MetaFederation::UKIPL.contains(entry, meets)
            }

            // Only include USA entries for meets directly affiliated with USAPL at any time,
            // or USA entries for NAPF/IPF meets after USAPL became IPF affiliate on 5 Dec 1997
            MetaFederation::USAPL => {
                is_from(Country::USA, entry, meet)
                    && (meet.federation == Federation::USAPL
                        || ((meet.federation == NAPF || meet.federation == IPF)
                            && meet.date >= date!(1997-12-05)
                            && meet.date <= date!(2021-11-07))
                        || (meet.federation == ADFPA && meet.date < date!(1997-12-05)))
            }
            // Include USAPL Australia results after metafederation formed from 2022-05-14.
            MetaFederation::USAPLAustralia => {
                meet.federation == Federation::USAPL
                    && entry.lifter_country == Some(Country::Australia)
                    && meet.date >= date!(2022-05-14)
            }
            MetaFederation::USPA => affiliation!(meet, entry, USPA, IPL),
            MetaFederation::USPATested => {
                entry.tested && MetaFederation::USPA.contains(entry, meets)
            }
            MetaFederation::USPC => affiliation!(meet, entry, USPC, IPC),
            MetaFederation::USPCTested => {
                entry.tested && MetaFederation::USPC.contains(entry, meets)
            }
            MetaFederation::VGPF => affiliation!(meet, entry, VGPF, IPF, EPF, KBGV, RBPF), // include flemish + belgian national + international results
            MetaFederation::VPF => affiliation!(meet, entry, VPF, IPF, AsianPF),
            MetaFederation::WelshPA => {
                affiliation!(meet, entry, WelshPA, IPF, EPF, BP, CommonwealthPF)
            }
            MetaFederation::WPNauru => affiliation!(meet, entry, WPNauru, WP),
            MetaFederation::WPUSA => affiliation!(meet, entry, WPUSA, WP),
            MetaFederation::WRPFAndAffiliates => {
                meet.federation.sanctioning_body(meet.date) == Some(Federation::WRPF)
            }
            MetaFederation::WRPFCANTested => meet.federation == Federation::WRPFCAN && entry.tested,
            MetaFederation::WRPFEurope => matches!(
                meet.federation,
                Federation::WRPFEurope
                    | Federation::WRPFBelarus
                    | Federation::WRPFBulgaria
                    | Federation::WRPFCRO
                    | Federation::WRPFDE
                    | Federation::WRPFEIRE
                    | Federation::WRPFFrance
                    | Federation::WRPFHUN
                    | Federation::WRPFIceland
                    | Federation::WRPFIreland
                    | Federation::WRPFItaly
                    | Federation::WRPFLatvia
                    | Federation::WRPFLithuania
                    | Federation::PLTRAW
                    | Federation::WRPFPOL
                    | Federation::WRPFPortugal
                    | Federation::WRPFSerbia
                    | Federation::WRPFSlovakia
                    | Federation::WRPFSlovenia
                    | Federation::WRPFSpain
                    | Federation::WRPFSweden
                    | Federation::WRPFUK
            ),
            MetaFederation::WRPFUKTested => meet.federation == Federation::WRPFUK && entry.tested,
            MetaFederation::WRPFUSA => match meet.federation {
                Federation::WRPF => match entry.lifter_country {
                    Some(Country::USA) => true,
                    None => meet.country == Country::USA,
                    _ => false,
                },
                _ => false,
            },
            MetaFederation::WRPFUSATested => {
                entry.tested && MetaFederation::WRPFUSA.contains(entry, meets)
            }
            MetaFederation::WRPFLatam => matches!(
                meet.federation,
                Federation::WRPFLatam
                    | Federation::WRPFMEX
                    | Federation::WRPFNIC
                    | Federation::WRPFArgentina
                    | Federation::WRPFBrazil
                    | Federation::WRPFChile
                    | Federation::WRPFColombia
                    | Federation::WRPFCosta
                    | Federation::WRPFEcuador
                    | Federation::WRPFHON
                    | Federation::WRPFPeru
                    | Federation::WRPFVenezuela
            ),
            MetaFederation::WUAPCRO => {
                (meet.federation == Federation::WUAPCRO || meet.federation == Federation::HPO)
                    && (entry.lifter_country.is_none()
                        || entry.lifter_country == Some(Country::Croatia))
            }
        }
    }
}

/// Pre-computed list of meets in a MetaFederation.
///
/// A meet is part of the MetaFederation if it contains
/// at least one entry such that `MetaFederation::contains(entry)`.
#[derive(Debug, Serialize, Deserialize)]
pub struct MetaFederationCache {
    /// Uses (MetaFederation as usize) as index to a list of meet_ids
    /// for that MetaFederation.
    cache: Vec<Vec<u32>>,
}

impl MetaFederationCache {
    pub fn meet_ids_for(&self, meta: MetaFederation) -> &[u32] {
        &self.cache[meta as usize]
    }

    /// Fill in the MetaFederationCache during CSV importation.
    ///
    /// The `entries` vector should be sorted by `entry.meet_id`,
    /// not by `entry.lifter_id` as it is post-importation.
    pub fn make(meets: &[Meet], entries: &[Entry]) -> MetaFederationCache {
        let num_metafeds: usize = MetaFederation::iter().count();

        // Vector of list of meets for each MetaFederation.
        let mut ret: Vec<Vec<u32>> = Vec::with_capacity(num_metafeds);
        ret.resize(num_metafeds, vec![]);

        let mut last_meet_id = 0;

        // Iterate by grouping entries from the same Meet.
        for (meet_id, meet_entries) in entries.iter().group_by(|e| e.meet_id).into_iter() {
            // Sanity checking that the entries argument is sorted by meet_id.
            assert!(last_meet_id <= meet_id);
            last_meet_id = meet_id;

            // Despite this collection, total importation time is about 12% lower when
            // the inner loop below can early-exit on positive results.
            let meet_entries: Vec<&Entry> = meet_entries.collect();

            for meta in MetaFederation::iter() {
                for entry in &meet_entries {
                    if meta.contains(entry, meets) {
                        ret[meta as usize].push(meet_id);
                        break;
                    }
                }
            }
        }

        // Since we're here already, sort the return vector by Date
        // in reverse order -- that's usually how it's consumed.
        for v in &mut ret {
            v.sort_unstable_by(|&a, &b| {
                meets[a as usize]
                    .date
                    .cmp(&meets[b as usize].date)
                    .reverse()
            });
        }

        MetaFederationCache { cache: ret }
    }
}

use super::live::build_yuzu_focused_region_byte_probe_live_snapshot_from_recommendations;
use super::types::*;

fn build_yuzu_focused_region_byte_probe_recommendation_from_live_watch_region(
    region: &YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion,
) -> YuzuFocusedRegionByteProbeRecommendation {
    YuzuFocusedRegionByteProbeRecommendation {
        reason: "live_probe_watchlist".to_string(),
        offset_source: "aggregated_live_probe_experiments".to_string(),
        base_address: region.base_address,
        base_address_hex: region.base_address_hex.clone(),
        end_address: region.end_address,
        end_address_hex: region.end_address_hex.clone(),
        region_size: usize::try_from(region.end_address.saturating_sub(region.base_address))
            .unwrap_or(0),
        protection: None,
        kind: None,
        signatures: region.signatures.clone(),
        selection_reason: region.selection_reason.clone(),
        baseline_changed_transition_count: 0,
        target_changed_transition_count: region.differing_experiment_count,
        baseline_total_differing_byte_count: 0,
        target_total_differing_byte_count: region.total_differing_byte_count,
        changed_offset_count: region.total_differing_offset_count,
        top_offsets: region
            .top_offsets
            .iter()
            .map(|offset| YuzuFocusedRegionByteOffsetVolatility {
                offset: offset.offset,
                offset_hex: offset.offset_hex.clone(),
                address: offset.address,
                address_hex: offset.address_hex.clone(),
                changed_transition_count: offset.differing_experiment_count,
                observed_values_hex: Vec::new(),
            })
            .collect(),
    }
}

pub(crate) fn recommend_yuzu_focused_region_byte_probe_live_watchlist(
    summary: &YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary,
    baseline_label: &str,
    target_label: &str,
    top_regions: usize,
    top_offsets_per_region: usize,
) -> Result<YuzuFocusedRegionByteProbeLiveWatchlistReport, String> {
    let group = summary
        .groups
        .iter()
        .find(|group| {
            group.baseline_label == baseline_label && group.target_label == target_label
        })
        .ok_or_else(|| {
            format!(
                "no focused region byte probe live experiment label pair found for {} -> {}",
                baseline_label, target_label
            )
        })?;

    let mut regions = group.top_regions.clone();
    regions.truncate(top_regions);
    for region in &mut regions {
        region.top_offsets.truncate(top_offsets_per_region);
    }

    Ok(YuzuFocusedRegionByteProbeLiveWatchlistReport {
        root_directory: summary.root_directory.clone(),
        baseline_label: baseline_label.to_string(),
        target_label: target_label.to_string(),
        experiment_count: group.experiment_count,
        top_regions,
        top_offsets_per_region,
        regions,
    })
}

pub(crate) fn build_yuzu_focused_region_byte_probe_live_snapshot_from_watchlist(
    watchlist: &YuzuFocusedRegionByteProbeLiveWatchlistReport,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeLiveSnapshotReport, String> {
    let recommendations = watchlist
        .regions
        .iter()
        .map(build_yuzu_focused_region_byte_probe_recommendation_from_live_watch_region)
        .collect::<Vec<_>>();

    build_yuzu_focused_region_byte_probe_live_snapshot_from_recommendations(
        "live_probe_watchlist",
        None,
        None,
        None,
        Some(watchlist.root_directory.clone()),
        Some(watchlist.baseline_label.clone()),
        Some(watchlist.target_label.clone()),
        watchlist.top_regions,
        watchlist.top_offsets_per_region,
        &recommendations,
        mod_name,
    )
}

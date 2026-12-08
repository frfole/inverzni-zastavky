use crate::database::DatabaseConnection;
use crate::importer::cisjr::CisjrImporter;
use crate::importer::cisjr::database::{
    BusLine, BusLineStop, BusSequence, NewBusLineStop, NewBusSequence, NewBusSequenceStop,
    NewBusStopDistance,
};
use crate::importer::cisjr::error::{ImportError, ImportErrorStep};
use crate::importer::cisjr::netex::impls::ReferenceResolver;
use crate::importer::cisjr::netex::types::PublicationDelivery;
use async_zip::base::read1::seek::ZipArchiveReader;
use diesel::{ExpressionMethods, HasQuery, QueryDsl};
use diesel_async::RunQueryDsl;
use futures::AsyncReadExt;
use std::collections::HashMap;
use tokio::io::BufReader;
use tokio_util::compat::TokioAsyncReadCompatExt;
use tracing::{debug_span, info_span};
use xxhash_rust::xxh3::xxh3_64;

impl CisjrImporter {
    /// Imports data from the zip downloaded by [`Self::download_data`]
    pub async fn import(&self, mut conn: DatabaseConnection) -> Result<(), ImportError> {
        let source_path = self.work_dir.join("bus-jdf.zip");
        let span = info_span!("Importing bus lines", file = source_path.to_str()).entered();
        // Open source archive
        let archive_file = tokio::fs::File::open(&source_path).await.map_err(|err| {
            ImportError::FailedToOpenZipArchive {
                err,
                path: source_path.clone(),
            }
        })?;
        // Read source archive
        let mut archive = ZipArchiveReader::open(BufReader::new(archive_file).compat())
            .await
            .map_err(|err| ImportError::FailedToReadZipArchive {
                err,
                path: source_path.clone(),
            })?;

        // Get number of entries in the archive
        let archive_num_entries =
            archive
                .ceocdr()
                .num_entries()
                .map_err(|err| ImportError::FailedToReadZipArchive {
                    err,
                    path: source_path.clone(),
                })?;
        // Iterate over all files in the archive
        for archive_entry_idx in 0..archive_num_entries {
            let span = debug_span!(
                "Importing bus lines from netex file",
                idx = archive_entry_idx,
                total = archive_num_entries
            )
            .entered();
            // Deserialize next archive file
            let publication_delivery: PublicationDelivery = {
                // Get next archive file
                let mut archive_file =
                    archive
                        .file(archive_entry_idx as usize)
                        .await
                        .map_err(|err| ImportError::FailedToReadZipArchive {
                            err,
                            path: source_path.clone(),
                        })?;

                // Read file content to string, because quick xml is not compatible with our archive_file
                let mut temp = String::new();
                archive_file
                    .read_to_string(&mut temp)
                    .await
                    .map_err(|err| ImportError::FailedToReadZipArchiveStd { err })?;

                // Deserialize the content
                quick_xml::de::from_str(&temp)
                    .map_err(|err| ImportError::FailedToParseNetex { err })?
            };

            // Iterate over the lines in the publication delivery
            for (_line_id, line) in publication_delivery.get_lines() {
                // Create the line
                diesel::insert_into(crate::schema::cisjr_bus_lines::table)
                    .values(BusLine {
                        line_number: line.public_code,
                    })
                    .on_conflict_do_nothing()
                    .execute(&mut conn)
                    .await
                    .map_err(|err| ImportError::DatabaseError {
                        err,
                        step: ImportErrorStep::CreateLines,
                    })?;

                // Insert line stops
                diesel::insert_into(crate::schema::cisjr_bus_line_stops::table)
                    .values(
                        publication_delivery
                            .get_stop_places()
                            .values()
                            .map(|e| NewBusLineStop {
                                line_number: line.public_code,
                                name: &e.name,
                            })
                            .collect::<Vec<_>>(),
                    )
                    .on_conflict_do_nothing()
                    .execute(&mut conn)
                    .await
                    .map_err(|err| ImportError::DatabaseError {
                        err,
                        step: ImportErrorStep::CreateLineStops,
                    })?;

                // Get inserted stops
                let stops = BusLineStop::query()
                    .filter(crate::schema::cisjr_bus_line_stops::line_number.eq(line.public_code))
                    .load(&mut conn)
                    .await
                    .map_err(|err| ImportError::DatabaseError {
                        err,
                        step: ImportErrorStep::CreateLineStops,
                    })?;
                // Create map of stop name to stop id
                let stop_to_id: HashMap<String, i64> =
                    HashMap::from_iter(stops.into_iter().map(|stop| (stop.name, stop.id)));

                // Insert stop distances
                let mut distances: HashMap<(i64, i64), (i32, i32)> = HashMap::new();
                for link in publication_delivery.get_service_links() {
                    let from_stop = stop_to_id[&publication_delivery
                        .resolve(&link.from_point_ref)
                        .expect("Stop should exist")
                        .name];
                    let to_stop = stop_to_id[&publication_delivery
                        .resolve(&link.to_point_ref)
                        .expect("Stop should exist")
                        .name];
                    if from_stop == to_stop {
                        // There are links that refer to the same name of stop (but not actual stop)
                        continue;
                    }
                    let entry = distances
                        .entry((from_stop.min(to_stop), from_stop.max(to_stop)))
                        .or_insert((0, 0));
                    entry.0 += link.distance;
                    entry.1 += 1;
                }
                diesel::insert_into(crate::schema::cisjr_bus_stop_distances::table)
                    .values(
                        distances
                            .into_iter()
                            .map(|((from, to), (total_distance, count))| NewBusStopDistance {
                                from_stop: from,
                                to_stop: to,
                                distance: total_distance / count,
                            })
                            .collect::<Vec<_>>(),
                    )
                    .on_conflict(diesel::upsert::on_constraint(
                        "cisjr_bus_stop_distances__uk",
                    ))
                    .do_update()
                    .set(crate::schema::cisjr_bus_stop_distances::distance.eq(
                        diesel::upsert::excluded(crate::schema::cisjr_bus_stop_distances::distance),
                    ))
                    .execute(&mut conn)
                    .await
                    .map_err(|err| ImportError::DatabaseError {
                        err,
                        step: ImportErrorStep::CreateStopDistances,
                    })?;

                // Extract service journey patterns and its stops
                let mut patterns = Vec::new();
                for pattern in publication_delivery.get_journey_patterns() {
                    // Get names and position of the stops in the journey
                    let mut pattern_stops = pattern
                        .points_in_sequence
                        .items
                        .iter()
                        .map(|stop| {
                            (
                                stop.order,
                                publication_delivery
                                    .resolve(&stop.scheduled_stop_point_ref)
                                    .expect("Stop should exist")
                                    .name
                                    .as_str(),
                            )
                        })
                        .collect::<Vec<_>>();
                    // Sort them by position (asc)
                    pattern_stops.sort_by_key(|e| e.0);

                    // Join stop names to form long string, that we can hash
                    let stop_list = pattern_stops
                        .iter()
                        .map(|e| e.1)
                        .collect::<Vec<_>>()
                        .join("@");

                    // Calculate hash of the stops in the pattern
                    let hash = xxh3_64(stop_list.as_bytes()) as i64;

                    // Add them to list of patterns
                    patterns.push((hash, pattern_stops));
                }

                // Insert sequences
                diesel::insert_into(crate::schema::cisjr_bus_sequences::table)
                    .values(
                        patterns
                            .iter()
                            .map(|e| NewBusSequence {
                                line_number: line.public_code,
                                hash: e.0,
                            })
                            .collect::<Vec<_>>(),
                    )
                    .on_conflict_do_nothing()
                    .execute(&mut conn)
                    .await
                    .map_err(|err| ImportError::DatabaseError {
                        err,
                        step: ImportErrorStep::CreateSequences,
                    })?;

                // Get inserted sequences
                let sequences = BusSequence::query()
                    .filter(crate::schema::cisjr_bus_sequences::line_number.eq(line.public_code))
                    .load(&mut conn)
                    .await
                    .map_err(|err| ImportError::DatabaseError {
                        err,
                        step: ImportErrorStep::CreateSequences,
                    })?;
                // Create map of sequence hash to sequence id
                let hash_to_sequence: HashMap<i64, i32> = HashMap::from_iter(
                    sequences
                        .into_iter()
                        .map(|sequence| (sequence.hash, sequence.id)),
                );

                // Insert sequence stops
                diesel::insert_into(crate::schema::cisjr_bus_sequence_stops::table)
                    .values(
                        patterns
                            .iter()
                            .map(|(pattern_hash, pattern_stops)| {
                                pattern_stops
                                    .iter()
                                    .map(|pattern_stop| NewBusSequenceStop {
                                        sequence: hash_to_sequence[pattern_hash],
                                        stop: stop_to_id[pattern_stop.1],
                                        position: pattern_stop.0 as i16,
                                    })
                                    .collect::<Vec<_>>()
                            })
                            .flatten()
                            .collect::<Vec<_>>(),
                    )
                    .on_conflict_do_nothing()
                    .execute(&mut conn)
                    .await
                    .map_err(|err| ImportError::DatabaseError {
                        err,
                        step: ImportErrorStep::CreateSequenceStops,
                    })?;
            }
            span.exit();
        }
        span.exit();
        Ok(())
    }
}

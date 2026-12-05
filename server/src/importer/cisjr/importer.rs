use crate::database::DatabaseConnection;
use crate::importer::cisjr::CisjrImporter;
use crate::importer::cisjr::database::{
    BusLine, BusSequence, LineStop, NewBusSequence, NewBusSequenceStop, NewLineStop,
};
use crate::importer::cisjr::netex::impls::ReferenceResolver;
use crate::importer::cisjr::netex::types::PublicationDelivery;
use async_zip::base::read1::seek::ZipArchiveReader;
use diesel::{ExpressionMethods, HasQuery, QueryDsl};
use diesel_async::RunQueryDsl;
use futures::AsyncReadExt;
use std::collections::HashMap;
use tokio::io::BufReader;
use tokio_util::compat::TokioAsyncReadCompatExt;
use xxhash_rust::xxh3::xxh3_64;

impl CisjrImporter {
    pub async fn import(&self, mut conn: DatabaseConnection) {
        let file = tokio::fs::File::open(self.work_dir.join("bus-jdf.zip"))
            .await
            .expect("Failed to open file");
        let mut archive = ZipArchiveReader::open(BufReader::new(file).compat())
            .await
            .expect("Failed to open archive");
        for i in 0..archive
            .ceocdr()
            .num_entries()
            .expect("Failed to get number of entries")
        {
            let mut inner_file = archive.file(i as usize).await.expect("Failed to get file");
            let mut temp = String::new();
            inner_file
                .read_to_string(&mut temp)
                .await
                .expect("Failed to read compressed file");
            let publication_delivery: PublicationDelivery =
                quick_xml::de::from_str(&temp).expect("Failed to create xml reader");
            for (line_id, line) in publication_delivery.get_lines() {
                // Insert line number
                println!("Inserting {}", line.public_code);
                diesel::insert_into(crate::schema::cisjr_bus_lines::table)
                    .values(BusLine {
                        line_number: line.public_code,
                    })
                    .on_conflict_do_nothing()
                    .execute(&mut conn)
                    .await
                    .expect("Failed to insert");

                // Insert line stops
                let new_stops = publication_delivery
                    .get_stop_places()
                    .values()
                    .map(|e| NewLineStop {
                        line_number: line.public_code,
                        name: &e.name,
                    })
                    .collect::<Vec<_>>();
                diesel::insert_into(crate::schema::cisjr_bus_line_stops::table)
                    .values(new_stops)
                    .on_conflict_do_nothing()
                    .execute(&mut conn)
                    .await
                    .expect("Failed to insert");

                let stops = LineStop::query()
                    .filter(
                        crate::schema::cisjr_bus_line_stops::dsl::line_number.eq(line.public_code),
                    )
                    .load(&mut conn)
                    .await
                    .expect("Failed to query stops");

                let mut stop_to_id = HashMap::new();
                for stop in stops {
                    stop_to_id.insert(stop.name, stop.id);
                }

                for pattern in publication_delivery.get_journey_patterns() {
                    let mut pattern_stops = Vec::new();
                    for pattern_stop in &pattern.points_in_sequence.items {
                        pattern_stops.push((
                            pattern_stop.order,
                            publication_delivery
                                .resolve(&pattern_stop.scheduled_stop_point_ref)
                                .expect("Stops should exist")
                                .name
                                .clone(),
                        ))
                    }
                    pattern_stops.sort_by_key(|e| e.0);
                    let stop_list = pattern_stops
                        .iter()
                        .map(|e| e.1.as_str())
                        .collect::<Vec<_>>()
                        .join("@");

                    let hash = xxh3_64(stop_list.as_bytes());

                    diesel::insert_into(crate::schema::cisjr_bus_sequences::table)
                        .values(NewBusSequence {
                            line_number: line.public_code,
                            hash: hash as i64,
                        })
                        .on_conflict_do_nothing()
                        .execute(&mut conn)
                        .await
                        .expect("Failed to insert");

                    let sequence = BusSequence::query()
                        .filter(crate::schema::cisjr_bus_sequences::dsl::hash.eq(hash as i64))
                        .first(&mut conn)
                        .await
                        .expect("Failed to query stops");

                    diesel::insert_into(crate::schema::cisjr_bus_sequence_stops::table)
                        .values(
                            pattern_stops
                                .iter()
                                .map(|(stop_order, stop_name)| NewBusSequenceStop {
                                    sequence: sequence.id,
                                    stop: stop_to_id[stop_name],
                                    position: *stop_order as i16,
                                })
                                .collect::<Vec<_>>(),
                        )
                        .on_conflict_do_nothing()
                        .execute(&mut conn)
                        .await
                        .expect("Failed to insert");
                }
            }
        }
    }
}

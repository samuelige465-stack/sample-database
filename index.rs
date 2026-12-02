#[derive(Deserialize)]
struct Verify {
    name: String,
    age: Option<u32>,
    mom_name: Option<String>,
    best_friend: Option<String>,
}

// Reads room.txt and checks whether the details match a saved person
async fn verify(Json(v): Json<Verify>) -> (StatusCode, String) {
    let content = fs::read_to_string("room.txt").unwrap_or_default();
    for line in content.lines() {
        // saved order: name, age, mom_name, best_friend, best_friends
        let f: Vec<&str> = line.split(',').collect();
        if f.len() < 5 || f[0] != v.name {
            continue;
        }
        let age_ok = v.age.map_or(true, |a| f[1] == a.to_string());
        let mom_ok = v.mom_name.as_ref().map_or(true, |m| f[2] == m);
        let friend_ok = v.best_friend.as_ref().map_or(true, |b| f[3] == b);
        if age_ok && mom_ok && friend_ok {
            return (StatusCode::OK, "MATCH".to_string());
        }
    }
    (StatusCode::NOT_FOUND, "NO MATCH".to_string())
}
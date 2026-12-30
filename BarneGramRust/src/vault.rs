use grammers_client::session::{Session, SessionData, storages::MemorySession};
use keyring::{Entry, Error};
use zeroize::Zeroizing;

const VERSION: u8 = 1;

fn encode(session: &MemorySession) -> Option<Zeroizing<Vec<u8>>> {
    let dc = session.home_dc_id().ok()?;
    let option = session.dc_option(dc).ok()??;
    let key = Zeroizing::new(option.auth_key?);
    let mut secret = Zeroizing::new(Vec::with_capacity(258));
    secret.push(VERSION);
    secret.push(u8::try_from(dc).ok()?);
    secret.extend_from_slice(key.as_ref());
    Some(secret)
}

fn decode(secret: &[u8]) -> Option<SessionData> {
    let [VERSION, dc, key @ ..] = secret else {
        return None;
    };
    let mut data = SessionData {
        home_dc: i32::from(*dc),
        ..Default::default()
    };
    data.dc_options.get_mut(&data.home_dc)?.auth_key = Some(key.try_into().ok()?);
    Some(data)
}

async fn access<T: Send + 'static>(
    api_id: i32,
    op: impl FnOnce(&Entry) -> Result<T, ()> + Send + 'static,
) -> Result<T, ()> {
    tokio::task::spawn_blocking(move || {
        let entry = Entry::new("BarneGramRust", &format!("telegram-{api_id}")).map_err(|_| ())?;
        op(&entry)
    })
    .await
    .map_err(|_| ())?
}

pub async fn read(api_id: i32) -> Result<Option<SessionData>, ()> {
    access(api_id, read_entry).await
}

fn read_entry(entry: &Entry) -> Result<Option<SessionData>, ()> {
    match entry.get_secret() {
        Ok(bytes) => decode(&Zeroizing::new(bytes)).map(Some).ok_or(()),
        Err(Error::NoEntry) => Ok(None),
        Err(_) => Err(()),
    }
}

pub async fn save(api_id: i32, session: &MemorySession) -> Result<(), ()> {
    let bytes = encode(session).ok_or(())?;
    access(api_id, move |entry| {
        entry.set_secret(&bytes).map_err(|_| ())
    })
    .await
}

pub async fn forget(api_id: i32) -> Result<(), ()> {
    access(api_id, forget_entry).await
}

fn forget_entry(entry: &Entry) -> Result<(), ()> {
    match entry.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(_) => Err(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_home_datacenter_survives_roundtrip() {
        let mut data = SessionData {
            home_dc: 3,
            ..Default::default()
        };
        data.dc_options.get_mut(&3).unwrap().auth_key = Some([7; 256]);
        data.dc_options.get_mut(&2).unwrap().auth_key = Some([9; 256]);
        let raw = encode(&MemorySession::from(data)).unwrap();
        let restored = decode(&raw).unwrap();
        assert_eq!(restored.home_dc, 3);
        assert_eq!(restored.dc_options[&3].auth_key, Some([7; 256]));
        assert!(restored.dc_options[&2].auth_key.is_none());
        assert!(restored.peer_infos.is_empty());
    }

    #[test]
    fn invalid_or_missing_data_cannot_start_session() {
        assert!(encode(&MemorySession::default()).is_none());
        let mut raw = vec![0; 258];
        raw[1] = 2;
        assert!(decode(&raw).is_none());
        raw[0] = VERSION;
        assert!(decode(&raw[..257]).is_none());
        raw[1] = 255;
        assert!(decode(&raw).is_none());
    }

    #[test]
    fn temporary_keyring_roundtrip_and_repeat_logout() {
        let cred = keyring::mock::MockCredential::default();
        let entry = Entry::new_with_credential(Box::new(cred));
        let mut data = SessionData::default();
        let home = data.home_dc;
        data.dc_options.get_mut(&home).unwrap().auth_key = Some([19; 256]);
        assert!(read_entry(&entry).unwrap().is_none());
        let bytes = encode(&MemorySession::from(data)).unwrap();
        entry.set_secret(&bytes).unwrap();
        let restored = read_entry(&entry).unwrap().unwrap();
        assert_eq!(restored.dc_options[&home].auth_key, Some([19; 256]));
        forget_entry(&entry).unwrap();
        assert!(read_entry(&entry).unwrap().is_none());
        forget_entry(&entry).unwrap();
        entry.set_secret(b"invalid").unwrap();
        assert!(read_entry(&entry).is_err());
    }
}

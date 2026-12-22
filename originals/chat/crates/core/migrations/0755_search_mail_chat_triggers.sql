CREATE FUNCTION search_room_key(room TEXT) RETURNS BIGINT
LANGUAGE sql IMMUTABLE PARALLEL SAFE AS $$
    SELECT hashtextextended(room, 0) & ((1::BIGINT << 48) - 1)
$$;

CREATE FUNCTION search_mail_membership_changed() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM search_touch(4::smallint, OLD.message_id, 1::smallint, 0::smallint, 0);
        RETURN OLD;
    END IF;
    PERFORM search_touch(4::smallint, NEW.message_id, 1::smallint, 0::smallint, 0);
    RETURN NEW;
END $$;
CREATE TRIGGER search_mail_membership_insert AFTER INSERT ON mail_mailbox_messages
    FOR EACH ROW EXECUTE FUNCTION search_mail_membership_changed();
CREATE TRIGGER search_mail_membership_update AFTER UPDATE OF is_deleted ON mail_mailbox_messages
    FOR EACH ROW EXECUTE FUNCTION search_mail_membership_changed();
CREATE TRIGGER search_mail_membership_delete AFTER DELETE ON mail_mailbox_messages
    FOR EACH ROW EXECUTE FUNCTION search_mail_membership_changed();

CREATE FUNCTION search_mail_message_deleted() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    PERFORM search_touch(4::smallint, OLD.id, 2::smallint, 0::smallint, 0);
    RETURN OLD;
END $$;
CREATE TRIGGER search_mail_message_deleted AFTER DELETE ON mail_messages
    FOR EACH ROW EXECUTE FUNCTION search_mail_message_deleted();

CREATE FUNCTION search_mailbox_role_changed() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    PERFORM search_touch(22::smallint, NEW.id, 3::smallint, 0::smallint, 0);
    RETURN NULL;
END $$;
CREATE TRIGGER search_mailbox_role_changed AFTER UPDATE OF role ON mail_mailboxes
    FOR EACH ROW EXECUTE FUNCTION search_mailbox_role_changed();

CREATE FUNCTION search_chat_event_changed() RETURNS TRIGGER LANGUAGE plpgsql AS $$
DECLARE
    original BIGINT;
BEGIN
    IF TG_OP = 'INSERT' THEN
        IF NEW.event_type <> 'm.room.message' THEN
            RETURN NULL;
        END IF;
        IF NEW.content -> 'm.relates_to' ->> 'rel_type' = 'm.replace' THEN
            SELECT stream_pos INTO original FROM chat_events
                WHERE event_id = NEW.content -> 'm.relates_to' ->> 'event_id';
            IF original IS NOT NULL THEN
                PERFORM search_touch(5::smallint, original, 1::smallint, 0::smallint, 0);
            END IF;
            RETURN NULL;
        END IF;
        PERFORM search_touch(5::smallint, NEW.stream_pos, 1::smallint, 0::smallint, 0);
        RETURN NULL;
    END IF;
    IF NEW.event_type = 'm.room.message' THEN
        PERFORM search_touch(5::smallint, NEW.stream_pos, 1::smallint, 0::smallint, 0);
    END IF;
    RETURN NULL;
END $$;
CREATE TRIGGER search_chat_event_insert AFTER INSERT ON chat_events
    FOR EACH ROW EXECUTE FUNCTION search_chat_event_changed();
CREATE TRIGGER search_chat_event_redacted AFTER UPDATE OF redacted_by ON chat_events
    FOR EACH ROW EXECUTE FUNCTION search_chat_event_changed();

CREATE FUNCTION search_chat_encryption_seen() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.event_type = 'm.room.encryption' THEN
        PERFORM search_touch(23::smallint, search_room_key(NEW.room_id), 2::smallint, 0::smallint, 0);
    END IF;
    RETURN NULL;
END $$;
CREATE TRIGGER search_chat_encryption_seen AFTER INSERT OR UPDATE ON chat_current_state
    FOR EACH ROW EXECUTE FUNCTION search_chat_encryption_seen();

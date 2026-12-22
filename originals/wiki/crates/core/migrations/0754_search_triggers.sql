CREATE FUNCTION search_wiki_page_changed() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM search_touch(2::smallint, OLD.id, 2::smallint, 0::smallint, 0);
        RETURN OLD;
    END IF;
    IF TG_OP = 'UPDATE' THEN
        IF NEW.parent_id IS DISTINCT FROM OLD.parent_id
            OR NEW.space_id <> OLD.space_id OR NEW.state <> OLD.state THEN
            PERFORM search_touch(2::smallint, NEW.id, 3::smallint, 0::smallint, 0);
            RETURN NEW;
        END IF;
    END IF;
    PERFORM search_touch(2::smallint, NEW.id, 1::smallint, 0::smallint, 0);
    RETURN NEW;
END $$;
CREATE TRIGGER search_wiki_page_insert AFTER INSERT ON wiki_pages
    FOR EACH ROW EXECUTE FUNCTION search_wiki_page_changed();
CREATE TRIGGER search_wiki_page_update
    AFTER UPDATE OF title, search_text, state, published_version, space_id, parent_id ON wiki_pages
    FOR EACH ROW EXECUTE FUNCTION search_wiki_page_changed();
CREATE TRIGGER search_wiki_page_delete AFTER DELETE ON wiki_pages
    FOR EACH ROW EXECUTE FUNCTION search_wiki_page_changed();

CREATE FUNCTION search_wiki_restriction_changed() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    PERFORM search_touch(2::smallint, CASE WHEN TG_OP = 'DELETE' THEN OLD.page_id ELSE NEW.page_id END, 3::smallint, 0::smallint, 0);
    RETURN NULL;
END $$;
CREATE TRIGGER search_wiki_restriction_changed AFTER INSERT OR UPDATE OR DELETE ON wiki_restrictions
    FOR EACH ROW EXECUTE FUNCTION search_wiki_restriction_changed();

CREATE FUNCTION search_wiki_space_changed() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    PERFORM search_touch(20::smallint, NEW.id, 3::smallint, 0::smallint, 0);
    RETURN NULL;
END $$;
CREATE TRIGGER search_wiki_space_changed AFTER UPDATE OF state, name ON wiki_spaces
    FOR EACH ROW EXECUTE FUNCTION search_wiki_space_changed();

CREATE FUNCTION search_issue_changed() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM search_touch(3::smallint, OLD.id, 2::smallint, 0::smallint, 0);
        RETURN OLD;
    END IF;
    PERFORM search_touch(3::smallint, NEW.id, 1::smallint, 0::smallint, 0);
    RETURN NEW;
END $$;
CREATE TRIGGER search_issue_insert AFTER INSERT ON issues
    FOR EACH ROW EXECUTE FUNCTION search_issue_changed();
CREATE TRIGGER search_issue_update
    AFTER UPDATE OF summary, description_text, project_id, reporter_id, labels ON issues
    FOR EACH ROW EXECUTE FUNCTION search_issue_changed();
CREATE TRIGGER search_issue_delete AFTER DELETE ON issues
    FOR EACH ROW EXECUTE FUNCTION search_issue_changed();

CREATE FUNCTION search_issue_comment_changed() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM search_touch(3::smallint, OLD.issue_id, 1::smallint, 0::smallint, 0);
        RETURN OLD;
    END IF;
    PERFORM search_touch(3::smallint, NEW.issue_id, 1::smallint, 0::smallint, 0);
    RETURN NEW;
END $$;
CREATE TRIGGER search_issue_comment_changed AFTER INSERT OR UPDATE OR DELETE ON issue_comments
    FOR EACH ROW EXECUTE FUNCTION search_issue_comment_changed();

CREATE FUNCTION search_project_changed() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    PERFORM search_touch(21::smallint, NEW.id, 3::smallint, 0::smallint, 0);
    RETURN NULL;
END $$;
CREATE TRIGGER search_project_changed AFTER UPDATE OF key, name, archived_at ON projects
    FOR EACH ROW EXECUTE FUNCTION search_project_changed();

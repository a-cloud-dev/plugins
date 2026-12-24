import asyncio
import io
import sys
import urllib.request

import nio

HOME = "http://127.0.0.1:8448"
WORD = "a-word-for-programs"


def good(answer):
    assert not isinstance(answer, nio.ErrorResponse), answer
    return answer




async def main():
    ada = nio.AsyncClient(HOME, "@ada:cloud.test")
    ben = nio.AsyncClient(HOME, "ben")
    wrong = await ada.login("a-wrong-word")
    assert isinstance(wrong, nio.LoginError), wrong
    good(await ada.login(WORD, device_name="nio of Ada"))
    good(await ben.login(WORD, device_name="nio of Ben"))
    assert ada.user_id == "@1:cloud.test"
    heard = []

    async def hear(room, event):
        heard.append((room.room_id, event.sender, event.body))

    ben.add_event_callback(hear, nio.RoomMessageText)
    good(await ada.sync(timeout=0))
    good(await ben.sync(timeout=0))
    made = good(await ada.room_create(name="Harbour tours", topic="Boats and guests", invite=[ben.user_id]))
    room = made.room_id
    good(await ben.sync(timeout=2000))
    assert ben.invited_rooms[room].inviter == ada.user_id
    good(await ben.join(room))
    good(await ben.sync(timeout=0))
    assert ben.rooms[room].display_name == "Harbour tours", ben.rooms[room].display_name
    assert ben.rooms[room].topic == "Boats and guests"
    assert ben.rooms[room].member_count == 2

    waiting = asyncio.create_task(ben.sync(timeout=10000))
    await asyncio.sleep(0.3)
    first = good(await ada.room_send(room, "m.room.message", {"msgtype": "m.text", "body": "The boat leaves at nine"}, tx_id="one"))
    again = good(await ada.room_send(room, "m.room.message", {"msgtype": "m.text", "body": "The boat leaves at nine"}, tx_id="one"))
    assert first.event_id == again.event_id
    good(await waiting)
    assert heard == [(room, ada.user_id, "The boat leaves at nine")], heard

    good(await ben.room_send(room, "m.reaction", {"m.relates_to": {"rel_type": "m.annotation", "event_id": first.event_id, "key": "\U0001f44d"}}, tx_id="two"))
    good(await ben.room_send(room, "m.room.message", {"msgtype": "m.text", "body": "I am there", "m.relates_to": {"m.in_reply_to": {"event_id": first.event_id}}}, tx_id="three"))
    good(await ben.room_read_markers(room, first.event_id, first.event_id))
    good(await ben.room_typing(room, True))
    good(await ada.sync(timeout=0))
    assert ada.rooms[room].typing_users == [ben.user_id]
    assert ben.user_id in ada.rooms[room].read_receipts
    good(await ben.room_typing(room, False))
    good(await ada.sync(timeout=0))

    file, _ = await ada.upload(io.BytesIO(b"08:00 Pier 3"), content_type="text/plain", filename="plan.txt", filesize=12)
    good(file)
    good(await ada.room_send(room, "m.room.message", {"msgtype": "m.file", "body": "plan.txt", "url": file.content_uri}, tx_id="four"))
    loaded = good(await ben.download(mxc=file.content_uri))
    assert loaded.body == b"08:00 Pier 3", loaded

    page = good(await ben.room_messages(room, start="", limit=3))
    older = good(await ben.room_messages(room, start=page.end, limit=50))
    kinds = [type(event).__name__ for event in page.chunk + older.chunk]
    assert "RoomMessageFile" in kinds and "RoomCreateEvent" not in kinds, kinds
    assert older.end is None

    members = good(await ada.joined_members(room))
    assert sorted(member.display_name for member in members.members) == ["Ada Winter", "Ben Okafor"]
    good(await ada.room_put_state(room, "m.room.topic", {"topic": "Only boats"}))
    denied = await ben.room_put_state(room, "m.room.name", {"name": "Mine"})
    assert isinstance(denied, nio.RoomPutStateError), denied
    good(await ada.room_redact(room, first.event_id, tx_id="five"))
    good(await ben.sync(timeout=0))
    assert ben.rooms[room].topic == "Only boats"
    context = good(await ben.room_context(room, first.event_id))
    assert isinstance(context.event, nio.RedactedEvent), context.event
    good(await ada.room_kick(room, ben.user_id))
    after = good(await ben.sync(timeout=0))
    assert list(after.rooms.leave) == [room], after.rooms
    assert isinstance(await ben.room_messages(room, start=""), nio.RoomMessagesError)
    good(await ada.get_displayname(ben.user_id))
    good(await ada.devices())
    good(await ada.logout())
    gone = await ada.whoami()
    assert isinstance(gone, nio.WhoamiError), gone
    await ada.close()
    await ben.close()


asyncio.run(main())
if "--finish" in sys.argv:
    try:
        urllib.request.urlopen(HOME + "/finished")
    except OSError:
        pass
print("nio was content")

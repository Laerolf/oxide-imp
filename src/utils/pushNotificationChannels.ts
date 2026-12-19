import { Channel, createChannel, Importance } from "@tauri-apps/plugin-notification"

export const channelIds = { messages: "messages" }

const channels: Channel[] = [{
  id: channelIds.messages,
  name: 'Messages',
  description: 'Notifications for mischievous messages.',
  importance: Importance.Default
}]

/**
 * Creates all push notification channels used in the app.
 * @see https://v2.tauri.app/plugin/notification/#channels
 */
export async function createChannels(): Promise<void> {
  await Promise.all(channels.map((channel) => {
    createChannel(channel)
  }))
}

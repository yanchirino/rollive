export const SideTab = {
  Chat: 'chat',
  GuestChat: 'guestChat',
  Destinations: 'destinations',
  Guests: 'guests',
} as const;

export type SideTab = (typeof SideTab)[keyof typeof SideTab];

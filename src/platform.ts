export const isMac = navigator.userAgent.includes("Mac OS");

/** What each system calls the same things. */
export const words = isMac
  ? {
      computer: "Mac",
      startup: "Open at login",
      waits: "Lamplight waits in the menu bar when you log in.",
      nothing: "Nothing found. If your Mac asked to find devices on local networks, choose Allow, then search again.",
      find: "To control your devices, click the Lamplight icon in the menu bar at the top of the screen.",
    }
  : {
      computer: "PC",
      startup: "Start with Windows",
      waits: "Lamplight waits by the clock when you sign in.",
      nothing: "Nothing found. Check that the device has power and is on this Wi-Fi.",
      find: "To control your devices, click the Lamplight icon by the clock. If you can't see it, click the small arrow there and drag the icon onto the taskbar.",
    };

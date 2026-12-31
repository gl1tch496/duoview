import {
  ConnectIcon,
  ControlIcon,
  DisplayIcon,
  PhoneIcon,
  SettingsIcon,
  type IconComponent,
} from "@/components/icons";

export interface NavigationItem {
  /** Its name in the texts. */
  name: "connect" | "control" | "displays" | "devices" | "settings";
  href: string;
  icon: IconComponent;
}

export const navigation: readonly NavigationItem[] = [
  { name: "connect", href: "/", icon: ConnectIcon },
  { name: "control", href: "/control", icon: ControlIcon },
  { name: "displays", href: "/displays", icon: DisplayIcon },
  { name: "devices", href: "/devices", icon: PhoneIcon },
  { name: "settings", href: "/settings", icon: SettingsIcon },
];

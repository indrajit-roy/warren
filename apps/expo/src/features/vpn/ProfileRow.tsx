import { observer } from "mobx-react-lite";
import { useState } from "react";
import { Pressable, StyleSheet, Text, View } from "react-native";
import Animated from "react-native-reanimated";
import type { Colors } from "@warren/core/tokens";
import type { VpnProfile } from "@warren/core/vpn-store";
import { vpnStore } from "@warren/core/vpn-store";
import type { SwitchPhase } from "../../common/AsyncSwitch";
import { AsyncSwitch } from "../../common/AsyncSwitch";
import { Button } from "../../common/Button";
import { Chevron } from "../../common/Chevron";
import { Collapsible } from "../../common/Collapsible";
import { colorFade } from "../../common/motion";
import { shared } from "../../common/styles";
import { useColors } from "../../common/theme";
import { DomainEditor } from "./DomainEditor";

type StatusKind = VpnProfile["status"]["kind"];

const statusLabels: Record<StatusKind, string> = {
  off: "Off",
  connecting: "Connecting…",
  connected: "Connected",
  failed: "Failed",
};

const switchPhases: Record<StatusKind, SwitchPhase> = {
  off: "idle",
  connecting: "busy",
  connected: "idle",
  failed: "failed",
};

/** Gives the colour of a status. One colour has one meaning in the whole app. */
function statusColor(kind: StatusKind, colors: Colors): string {
  const byKind = {
    off: colors.ink2,
    connecting: colors.warn,
    connected: colors.up,
    failed: colors.down,
  };
  return byKind[kind];
}

/**
 * One profile: a row with the name and the connect switch. Below the name, one line gives the
 * status in its colour, then the DNS servers of a connected profile or the reason of a failure.
 * A press on the row opens the details: the domains (quiet text until "Edit") and removal.
 */
export const ProfileRow = observer(function ProfileRow({ profile }: { profile: VpnProfile }) {
  const colors = useColors();
  const [isOpen, setIsOpen] = useState(false);
  const [isEditing, setIsEditing] = useState(false);
  // The grey block shows only with the pointer over the profile. An open profile has no grey.
  const [isHovered, setIsHovered] = useState(false);
  const { id, status } = profile;
  const isActive = status.kind === "connecting" || status.kind === "connected";
  const enabledDomains = profile.domains.filter((entry) => entry.enabled);
  const offCount = profile.domains.length - enabledDomains.length;
  const color = statusColor(status.kind, colors);
  const statusDetail =
    status.kind === "failed"
      ? status.reason
      : status.kind === "connected" && profile.dnsServers.length > 0
        ? `DNS ${profile.dnsServers.join(", ")}`
        : undefined;

  return (
    <Animated.View
      testID={`vpn-profile:${id}`}
      onPointerEnter={() => setIsHovered(true)}
      onPointerLeave={() => setIsHovered(false)}
      style={[
        styles.profile,
        { backgroundColor: isHovered ? colors.hover : "transparent" },
        colorFade,
      ]}
    >
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={`Details of ${id}`}
        aria-expanded={isOpen}
        onPress={() => setIsOpen(!isOpen)}
        testID="vpn-row"
        style={styles.row}
      >
        <View style={shared.grow}>
          <Text numberOfLines={1} style={[shared.name, { color: colors.title }]}>
            {id}
          </Text>
          <Text numberOfLines={1} style={[shared.small, { color: colors.ink2 }]}>
            <Text testID="vpn-status" style={{ color }}>
              {statusLabels[status.kind]}
            </Text>
            {statusDetail !== undefined && ` · ${statusDetail}`}
          </Text>
        </View>
        <AsyncSwitch
          label={`${id} VPN`}
          value={isActive}
          phase={switchPhases[status.kind]}
          onColor={colors.upTrack}
          testID="vpn-connect"
          onChange={() => void (isActive ? vpnStore.disconnect(id) : vpnStore.connect(id))}
        />
        <Chevron isOpen={isOpen} color={colors.ink3} />
      </Pressable>

      <Collapsible isOpen={isOpen}>
        <View style={styles.detail}>
          <View style={styles.detailLine}>
            <Text style={[shared.body, styles.term, { color: colors.ink2 }]}>Domains</Text>
            <View style={shared.grow}>
              {isEditing ? (
                <DomainEditor profile={profile} onDone={() => setIsEditing(false)} />
              ) : (
                <View style={[shared.line, shared.wrap, styles.valueLine]}>
                  <Text
                    style={[
                      shared.body,
                      styles.valueText,
                      { color: enabledDomains.length ? colors.ink : colors.ink2 },
                    ]}
                  >
                    {enabledDomains.map((entry) => entry.domain).join(", ") ||
                      "None. No name uses this VPN."}
                    {offCount > 0 && <Text style={{ color: colors.ink2 }}> · {offCount} off</Text>}
                  </Text>
                  <Button
                    label="Edit"
                    look="textAccent"
                    testID="vpn-edit"
                    onPress={() => setIsEditing(true)}
                  />
                </View>
              )}
            </View>
          </View>
          <View style={styles.detailLine}>
            <Text style={[shared.body, styles.term, { color: colors.ink2 }]}>Profile</Text>
            {vpnStore.removalAsked === id ? (
              <View style={[shared.line, shared.wrap, shared.grow, styles.valueLine]}>
                <Text style={[shared.body, { color: colors.ink }]}>
                  Remove this profile and its saved keys?
                </Text>
                <Button label="Cancel" look="fill" onPress={() => vpnStore.askRemoval(undefined)} />
                <Button
                  label="Remove"
                  look="danger"
                  onPress={() => void vpnStore.removeProfile(id)}
                />
              </View>
            ) : (
              <View style={[shared.line, shared.grow, styles.valueLine]}>
                <Button
                  label="Remove profile"
                  look="textDanger"
                  disabled={isActive}
                  onPress={() => vpnStore.askRemoval(id)}
                />
                {isActive && (
                  <Text style={[shared.body, { color: colors.ink2 }]}>Disconnect first.</Text>
                )}
              </View>
            )}
          </View>
        </View>
      </Collapsible>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  row: {
    flexDirection: "row",
    alignItems: "center",
    gap: 14,
    minHeight: 58,
    paddingHorizontal: 12,
  },
  profile: { borderRadius: 12 },
  detail: { gap: 6, paddingHorizontal: 12, paddingBottom: 8 },
  detailLine: { flexDirection: "row", gap: 12 },
  // Each line of the details is 26 high, so a label is level with the first line of its value.
  term: { width: 76, lineHeight: 26 },
  valueLine: { minHeight: 26, columnGap: 14 },
  valueText: { lineHeight: 20, paddingVertical: 3 },
});

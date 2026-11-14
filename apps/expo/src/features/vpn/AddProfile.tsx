import { observer } from "mobx-react-lite";
import { Platform, StyleSheet, Text, TextInput, View } from "react-native";
import { vpnStore } from "@control-plane/core/vpn-store";
import { Button } from "../../common/Button";
import { shared } from "../../common/styles";
import { useColors } from "../../common/theme";

/** Opens the file selector of the web view and gives the chosen .ovpn file to the store. */
function chooseProfileFile(): void {
  const input = document.createElement("input");
  input.type = "file";
  input.accept = ".ovpn";
  input.onchange = () => {
    const file = input.files?.[0];
    if (file) void vpnStore.importProfile(file);
  };
  input.click();
}

/**
 * The "add a profile" block: one line for each way to add, with the same label column as the
 * details of a profile. A Pritunl link, or an .ovpn file (web view only).
 */
export const AddProfile = observer(function AddProfile() {
  const colors = useColors();
  const isImporting = vpnStore.view?.importing ?? false;
  return (
    <View style={[shared.surface, styles.addBlock, { backgroundColor: colors.surface }]}>
      <View style={styles.option}>
        <Text style={[shared.body, styles.term, { color: colors.ink3 }]}>Pritunl link</Text>
        <View style={[shared.grow, styles.value]}>
          <View style={shared.line}>
            <TextInput
              accessibilityLabel="Pritunl link"
              autoCapitalize="none"
              autoCorrect={false}
              autoFocus
              placeholder="pritunl://vpn.example.com/ku/…"
              placeholderTextColor={colors.ink3}
              style={[shared.input, { backgroundColor: colors.fill, color: colors.ink }]}
              value={vpnStore.linkDraft}
              onChangeText={(text) => vpnStore.setLinkDraft(text)}
              onSubmitEditing={() => void vpnStore.importLink()}
            />
            <Button
              label={isImporting ? "Importing…" : "Import link"}
              look="accent"
              disabled={isImporting}
              onPress={() => void vpnStore.importLink()}
            />
          </View>
          <Text style={[shared.small, styles.hint, { color: colors.ink3 }]}>
            A link adds each profile that it holds, and it replaces a profile that has the same
            name.
          </Text>
        </View>
      </View>
      {Platform.OS === "web" && (
        <View style={styles.option}>
          <Text style={[shared.body, styles.term, { color: colors.ink3 }]}>.ovpn file</Text>
          <Button label="Choose a file…" onPress={chooseProfileFile} />
        </View>
      )}
    </View>
  );
});

const styles = StyleSheet.create({
  // 16 at the sides puts the labels in line with the names in the profile list.
  addBlock: { paddingVertical: 12, paddingHorizontal: 16, gap: 12, marginBottom: 6 },
  option: { flexDirection: "row", gap: 12 },
  term: { width: 84, lineHeight: 28 },
  value: { gap: 6 },
  hint: { fontWeight: "400" },
});

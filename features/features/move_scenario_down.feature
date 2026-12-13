Feature: Move a scenario down
  People allowed to write in a project move the scenarios of their draft features down, except the
  background.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Sign up" has the scenario "Signing up"
    And "Sign up" has the scenario "Signing in"
    And "Sign up" has the scenario "Signing out"

  Scenario: Moving a scenario down
    Given I am signed in as Alice
    When I want to move the scenario down with:
      | feature  | Sign up    |
      | scenario | Signing in |
    Then the answer contains:
      | scenarios | Signing up, Signing out, Signing in |

  Scenario: The last scenario cannot move down
    Given I am signed in as Alice
    When I want to move the scenario down with:
      | feature  | Sign up     |
      | scenario | Signing out |
    Then it fails because the scenario cannot move down

  Scenario: The background cannot move down
    Given the scenario "Signing up" of "Sign up" is the background
    And I am signed in as Alice
    When I want to move the scenario down with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because the scenario cannot move down

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to move the scenario down with:
      | feature  | Sign up    |
      | scenario | Signing in |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to move the scenario down with:
      | feature  | Sign up    |
      | scenario | Signing in |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to move the scenario down with:
      | feature  | Sign up    |
      | scenario | Signing in |
    Then it fails because the project is archived

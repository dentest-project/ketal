Feature: Move a feature
  People allowed to write in a project move its features to another folder of the same
  project. Two features of the same folder cannot have the same title.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And Alice created the private project "Shuttle"
    And "root of Rocket" contains the folder "Archive"
    And "Archive" contains the feature "Log in"
    And "root of Shuttle" contains the folder "Docs"

  Scenario: Moving a feature
    Given I am signed in as Alice
    When I want to move the feature with:
      | feature | Sign up |
      | folder  | Archive |
    And I want to show the folder with:
      | folder | Archive |
    Then the answer contains:
      | features | Log in, Sign up |

  Scenario: Features that are not drafts can be moved
    Given the feature "Sign up" is live
    And I am signed in as Alice
    When I want to move the feature with:
      | feature | Sign up |
      | folder  | Archive |
    Then the answer contains:
      | folder | Archive |

  Scenario: The folder already has a feature with this title
    Given "Archive" contains the feature "Sign Up!"
    And I am signed in as Alice
    When I want to move the feature with:
      | feature | Sign up |
      | folder  | Archive |
    Then it fails because the feature already exists

  Scenario: Features cannot be moved to another project
    Given I am signed in as Alice
    When I want to move the feature with:
      | feature | Sign up |
      | folder  | Docs    |
    Then it fails because the feature cannot be moved to another project

  Scenario: Members who may only read cannot move features
    Given I am signed in as Bob
    When I want to move the feature with:
      | feature | Sign up |
      | folder  | Archive |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to move the feature with:
      | feature | Sign up |
      | folder  | Archive |
    Then it fails because the project is archived
